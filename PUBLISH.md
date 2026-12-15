# Publishing AimRust Releases

AimRust uses a zero-dependency release CLI (`scripts/release/release-tool.mjs`) paired with GitHub Actions (`.github/workflows/release.yml`) to build and publish **Linux (x86_64 AppImage)** and **Windows (x86_64 `.zip`)** releases automatically.

## Branch & Tag Rules
- **Live release branch:** `production`
- **Tag format:** Annotated SemVer tag `v<X.Y.Z>` (e.g., `v0.1.4`)
- **Zero-emoji policy:** `RELEASE.md` and `CHANGELOG.md` must contain **strictly zero emojis** (enforced locally and in CI).
- **Versioned files kept in sync automatically:**
  - `Cargo.toml`
  - `Cargo.lock` (`AimRust` package entry)
  - `packaging/io.github.michaelx17.AimRust.desktop`
  - `packaging/io.github.michaelx17.AimRust.metainfo.xml`
  - `packaging/.appimage-hub.json`

## One-Command AI / Human Release Flow

1. **Sync & commit your changes first** using conventional commit messages (`feat:`, `fix:`, `perf:`, `refactor:`, `chore:`):
   ```bash
   node scripts/dev/sync-check.mjs --fetch
   ```
2. **Preview the next release (dry run, touches no files):**
   ```bash
   node scripts/release/release-tool.mjs publish patch \
     --summary "Short single-sentence summary of this release." \
     --dry-run
   ```
   *(Replace `patch` with `minor`, `major`, or an explicit `X.Y.Z` as needed.)*
3. **Publish the release (bumps versions, generates emoji-free `RELEASE.md` + `CHANGELOG.md`, runs `cargo check` / `cargo clippy` / `cargo test`, commits, tags `vX.Y.Z`, and pushes):**
   ```bash
   node scripts/release/release-tool.mjs publish patch \
     --summary "Short single-sentence summary of this release."
   ```
4. **GitHub Actions takes over:** Pushing `vX.Y.Z` triggers `.github/workflows/release.yml`, which verifies parity, builds Linux AppImage + Windows `.zip`, computes SHA-256 checksums, injects them into the release notes, and publishes the GitHub Release.

## Individual CLI Subcommands
- `node scripts/release/release-tool.mjs next [patch|minor|major|X.Y.Z] [--json]`
- `node scripts/release/release-tool.mjs bump <patch|minor|major|X.Y.Z>`
- `node scripts/release/release-tool.mjs notes [X.Y.Z] [--summary "..."] [--dry-run]`
- `node scripts/release/release-tool.mjs prepare [patch|minor|major|X.Y.Z] [--summary "..."]`
- `node scripts/release/release-tool.mjs checksum --dir dist --version <X.Y.Z>`
- `node scripts/release/release-tool.mjs verify [--dir dist] [--tag vX.Y.Z] [--check-notes]`

## Fallback When Interactive Git Credentials Are Required
If an AI assistant runs `publish` and `git push` blocks on an interactive credential prompt or hardware key:
1. Run `node scripts/release/release-tool.mjs prepare <bump> --summary "..."` so all files, notes, and local Cargo gates are verified.
2. Commit, tag, and push from your local terminal:
   ```bash
   git add -A
   git commit -m "chore: release v<X.Y.Z>"
   git tag -a v<X.Y.Z> -m "AimRust v<X.Y.Z>"
   git push origin production v<X.Y.Z>
   ```
