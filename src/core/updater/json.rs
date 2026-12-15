//! Minimal zero-dependency JSON parser for GitHub Releases `/releases/latest` payloads.

/// Parsed asset entry from GitHub Releases API JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

/// Parsed release payload from `GET /repos/{owner}/{repo}/releases/latest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubRelease {
    pub tag_name: String,
    pub published_at: String,
    pub body: String,
    pub assets: Vec<GitHubAsset>,
}

/// Parses a GitHub Releases API JSON object into `GitHubRelease`.
pub fn parse_github_release_json(input: &str) -> Result<GitHubRelease, String> {
    let mut p = JsonParser::new(input);
    p.skip_ws();
    p.expect_byte(b'{')?;

    let mut tag_name = String::new();
    let mut published_at = String::new();
    let mut body = String::new();
    let mut assets = Vec::new();

    loop {
        p.skip_ws();
        if p.peek() == Some(b'}') {
            break;
        }
        let key = p.parse_string()?;
        p.skip_ws();
        p.expect_byte(b':')?;
        p.skip_ws();

        match key.as_str() {
            "tag_name" => tag_name = p.parse_string_or_null()?,
            "published_at" => published_at = p.parse_string_or_null()?,
            "body" => body = p.parse_string_or_null()?,
            "assets" => assets = p.parse_assets_array()?,
            _ => p.skip_value()?,
        }

        p.skip_ws();
        if p.peek() == Some(b',') {
            p.pos += 1;
        } else {
            p.expect_byte(b'}')?;
            break;
        }
    }

    if tag_name.is_empty() {
        return Err("GitHub release JSON is missing tag_name.".into());
    }
    Ok(GitHubRelease {
        tag_name,
        published_at,
        body,
        assets,
    })
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), String> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(format!("Malformed JSON near byte {}", self.pos)),
        }
    }

    fn parse_string_or_null(&mut self) -> Result<String, String> {
        if self.bytes[self.pos..].starts_with(b"null") {
            self.pos += 4;
            return Ok(String::new());
        }
        self.parse_string()
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| "Truncated JSON escape".to_string())?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or_else(|| "Truncated JSON unicode escape".to_string())?;
                            self.pos += 4;
                            let code = u32::from_str_radix(
                                std::str::from_utf8(hex).unwrap_or("003f"),
                                16,
                            )
                            .unwrap_or(0xFFFD);
                            if let Some(ch) = char::from_u32(code) {
                                out.push(ch);
                            }
                        }
                        other => out.push(other as char),
                    }
                }
                _ => {
                    let start = self.pos - 1;
                    let mut end = self.pos;
                    while end < self.bytes.len()
                        && self.bytes[end] != b'"'
                        && self.bytes[end] != b'\\'
                    {
                        end += 1;
                    }
                    let slice = std::str::from_utf8(&self.bytes[start..end])
                        .map_err(|_| "Invalid UTF-8 in JSON string".to_string())?;
                    out.push_str(slice);
                    self.pos = end;
                }
            }
        }
        Err("Unterminated JSON string".into())
    }

    fn parse_u64(&mut self) -> Result<u64, String> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or_else(|| format!("Invalid JSON integer near byte {start}"))
    }

    fn parse_assets_array(&mut self) -> Result<Vec<GitHubAsset>, String> {
        self.expect_byte(b'[')?;
        let mut assets = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                break;
            }
            assets.push(self.parse_asset_object()?);
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.pos += 1;
            } else {
                self.expect_byte(b']')?;
                break;
            }
        }
        Ok(assets)
    }

    fn parse_asset_object(&mut self) -> Result<GitHubAsset, String> {
        self.expect_byte(b'{')?;
        let mut name = String::new();
        let mut download_url = String::new();
        let mut size = 0u64;

        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                break;
            }
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect_byte(b':')?;
            self.skip_ws();
            match key.as_str() {
                "name" => name = self.parse_string_or_null()?,
                "browser_download_url" => download_url = self.parse_string_or_null()?,
                "size" => size = self.parse_u64()?,
                _ => self.skip_value()?,
            }
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.pos += 1;
            } else {
                self.expect_byte(b'}')?;
                break;
            }
        }
        Ok(GitHubAsset {
            name,
            download_url,
            size,
        })
    }

    fn skip_value(&mut self) -> Result<(), String> {
        self.skip_ws();
        match self.peek() {
            Some(b'"') => {
                let _ = self.parse_string()?;
                Ok(())
            }
            Some(b'{') => {
                self.pos += 1;
                loop {
                    self.skip_ws();
                    if self.peek() == Some(b'}') {
                        self.pos += 1;
                        return Ok(());
                    }
                    let _ = self.parse_string()?;
                    self.skip_ws();
                    self.expect_byte(b':')?;
                    self.skip_value()?;
                    self.skip_ws();
                    if self.peek() == Some(b',') {
                        self.pos += 1;
                    } else {
                        self.expect_byte(b'}')?;
                        return Ok(());
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                loop {
                    self.skip_ws();
                    if self.peek() == Some(b']') {
                        self.pos += 1;
                        return Ok(());
                    }
                    self.skip_value()?;
                    self.skip_ws();
                    if self.peek() == Some(b',') {
                        self.pos += 1;
                    } else {
                        self.expect_byte(b']')?;
                        return Ok(());
                    }
                }
            }
            Some(_) => {
                while let Some(b) = self.peek() {
                    if matches!(b, b',' | b'}' | b']') || b.is_ascii_whitespace() {
                        break;
                    }
                    self.pos += 1;
                }
                Ok(())
            }
            None => Err("Unexpected end of JSON".into()),
        }
    }
}
