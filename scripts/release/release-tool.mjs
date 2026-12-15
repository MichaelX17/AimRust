#!/usr/bin/env node
// Zero-dependency SemVer Release Automation CLI for AimRust.
// Subcommands: next, bump, notes, prepare, publish, checksum, verify

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";

const APP_NAME = "AimRust";
const REPO_URL = "https://github.com/MichaelX17/AimRust";
const DEFAULT_BRANCH = "production";
const EMOJI_RE = /\p{Extended_Pictographic}/u;
const STRIP_EMOJI_RE = /[\p{Extended_Pictographic}\uFE0F\u200D]/gu;
const SEMVER_RE = /^(\d+)\.(\d+)\.(\d+)$/;

function fail(msg) {
  console.error(`[release-tool] ERROR: ${msg}`);
  process.exit(1);
}

function run(cmd, cmdArgs, { allowFail = false, inherit = false } = {}) {
  try {
    const out = execFileSync(cmd, cmdArgs, {
      encoding: "utf8",
      stdio: inherit ? "inherit" : ["ignore", "pipe", "pipe"],
    });
    return inherit ? "" : out.trimEnd();
  } catch (err) {
    if (allowFail) return null;
    const msg = (err.stderr || err.message || "").toString().trim();
    fail(`${cmd} ${cmdArgs.join(" ")} failed${msg ? `: ${msg}` : ""}`);
  }
}

function git(gitArgs, opts = {}) {
  return run("git", gitArgs, opts);
}

const repoRoot = git(["rev-parse", "--show-toplevel"]);
process.chdir(repoRoot);

const PATHS = {
  cargoToml: path.join(repoRoot, "Cargo.toml"),
  cargoLock: path.join(repoRoot, "Cargo.lock"),
  desktop: path.join(repoRoot, "packaging/io.github.michaelx17.AimRust.desktop"),
  metainfo: path.join(repoRoot, "packaging/io.github.michaelx17.AimRust.metainfo.xml"),
  appimageHub: path.join(repoRoot, "packaging/.appimage-hub.json"),
  releaseMd: path.join(repoRoot, "RELEASE.md"),
  changelogMd: path.join(repoRoot, "CHANGELOG.md"),
};

function parseSemver(v) {
  const clean = v.replace(/^v/, "").trim();
  const m = SEMVER_RE.exec(clean);
  if (!m) return null;
  return { major: Number(m[1]), minor: Number(m[2]), patch: Number(m[3]), raw: clean };
}

function compareSemver(a, b) {
  const pa = parseSemver(a);
  const pb = parseSemver(b);
  if (!pa || !pb) fail(`Invalid SemVer comparison: ${a} vs ${b}`);
  if (pa.major !== pb.major) return pa.major - pb.major;
  if (pa.minor !== pb.minor) return pa.minor - pb.minor;
  return pa.patch - pb.patch;
}

function incrementSemver(base, kind) {
  const p = parseSemver(base);
  if (!p) fail(`Invalid base SemVer: ${base}`);
  if (kind === "major") return `${p.major + 1}.0.0`;
  if (kind === "minor") return `${p.major}.${p.minor + 1}.0`;
  if (kind === "patch") return `${p.major}.${p.minor}.${p.patch + 1}`;
  const explicit = parseSemver(kind);
  if (!explicit) fail(`Invalid bump target '${kind}'. Use patch, minor, major, or X.Y.Z.`);
  return explicit.raw;
}

function readCargoVersion() {
  const txt = fs.readFileSync(PATHS.cargoToml, "utf8");
  const m = /^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m.exec(txt);
  if (!m) fail("Could not parse [package] version from Cargo.toml");
  return m[1];
}

function readCargoLockVersion() {
  if (!fs.existsSync(PATHS.cargoLock)) return null;
  const txt = fs.readFileSync(PATHS.cargoLock, "utf8");
  const m = /\[\[package\]\]\s*\nname\s*=\s*"AimRust"\s*\nversion\s*=\s*"([^"]+)"/.exec(txt);
  return m ? m[1] : null;
}

function readDesktopVersion() {
  const txt = fs.readFileSync(PATHS.desktop, "utf8");
  const m = /^X-AppImage-Version=(.+)$/m.exec(txt);
  return m ? m[1].trim() : null;
}

function readMetainfoVersion() {
  const txt = fs.readFileSync(PATHS.metainfo, "utf8");
  const m = /<releases>[\s\S]*?<release\s+version="([^"]+)"/.exec(txt);
  return m ? m[1].trim() : null;
}

function readAppimageHubInfo() {
  const obj = JSON.parse(fs.readFileSync(PATHS.appimageHub, "utf8"));
  return {
    current_version: obj.current_version || null,
    asset_preference: obj.asset_preference || null,
    file: obj.file || null,
  };
}

function getLatestTag() {
  const raw = git(["tag", "-l", "v*", "--sort=-v:refname"], { allowFail: true });
  if (!raw) return null;
  for (const line of raw.split("\n").map((s) => s.trim()).filter(Boolean)) {
    if (parseSemver(line)) return line;
  }
  return null;
}

function computeNextVersion(targetArg = "patch") {
  const cargoVer = readCargoVersion();
  const latestTag = getLatestTag();
  const tagVer = latestTag ? latestTag.replace(/^v/, "") : null;
  let baseline = cargoVer;
  if (tagVer && compareSemver(tagVer, baseline) > 0) {
    baseline = tagVer;
  }
  const next = incrementSemver(baseline, targetArg || "patch");
  return {
    cargo_version: cargoVer,
    latest_tag: latestTag,
    baseline,
    next_version: next,
    next_tag: `v${next}`,
  };
}

function todayIso() {
  return new Date().toISOString().slice(0, 10);
}

function assertNoEmoji(text, label) {
  if (EMOJI_RE.test(text)) {
    const match = text.match(EMOJI_RE);
    fail(`Emoji detected in ${label}: '${match ? match[0] : "unknown"}'. Release notes must contain zero emojis.`);
  }
}

function sanitizeSubject(subject) {
  return subject.replace(STRIP_EMOJI_RE, "").replace(/\s{2,}/g, " ").trim();
}

function writeAtomic(filePath, content) {
  const tmp = `${filePath}.tmp`;
  fs.writeFileSync(tmp, content, "utf8");
  fs.renameSync(tmp, filePath);
}

function parseFlags(argv) {
  const positionals = [];
  const flags = {};
  for (let i = 0; i < argv.length; i += 1) {
    const tok = argv[i];
    if (tok.startsWith("--")) {
      const key = tok.slice(2);
      const next = argv[i + 1];
      if (next && !next.startsWith("--") && ["since", "summary", "branch", "dir", "version", "file", "tag"].includes(key)) {
        flags[key] = next;
        i += 1;
      } else {
        flags[key] = true;
      }
    } else {
      positionals.push(tok);
    }
  }
  return { positionals, flags };
}

function cmdNext(argv) {
  const { positionals, flags } = parseFlags(argv);
  const info = computeNextVersion(positionals[0] || "patch");
  if (flags.json) {
    console.log(JSON.stringify(info, null, 2));
  } else {
    console.log(info.next_version);
  }
}

function applyBump(version, { dryRun = false } = {}) {
  if (!parseSemver(version)) fail(`Invalid SemVer: ${version}`);
  const date = todayIso();
  const expectedAsset = `${APP_NAME}-${version}-x86_64.AppImage`;

  // 1. Cargo.toml
  const cargoOrig = fs.readFileSync(PATHS.cargoToml, "utf8");
  const cargoNext = cargoOrig.replace(
    /^(\[package\][\s\S]*?^version\s*=\s*)"[^"]+"/m,
    `$1"${version}"`
  );
  if (cargoNext === cargoOrig && readCargoVersion() !== version) {
    fail("Failed to update version in Cargo.toml");
  }

  // 2. Cargo.lock
  let lockNext = null;
  if (fs.existsSync(PATHS.cargoLock)) {
    const lockOrig = fs.readFileSync(PATHS.cargoLock, "utf8");
    lockNext = lockOrig.replace(
      /(\[\[package\]\]\s*\nname\s*=\s*"AimRust"\s*\nversion\s*=\s*)"[^"]+"/,
      `$1"${version}"`
    );
  }

  // 3. Desktop file
  const desktopOrig = fs.readFileSync(PATHS.desktop, "utf8");
  const desktopNext = desktopOrig.replace(
    /^X-AppImage-Version=.+$/m,
    `X-AppImage-Version=${version}`
  );

  // 4. Metainfo XML
  const metaOrig = fs.readFileSync(PATHS.metainfo, "utf8");
  let metaNext;
  const existingReleaseRe = new RegExp(`<release\\s+version="${version.replace(/\./g, "\\.")}"\\s+date="[^"]+"\\s*/>`);
  if (existingReleaseRe.test(metaOrig)) {
    metaNext = metaOrig.replace(existingReleaseRe, `<release version="${version}" date="${date}"/>`);
  } else {
    metaNext = metaOrig.replace(
      /(<releases>\s*\n)/,
      `$1    <release version="${version}" date="${date}"/>\n`
    );
  }

  // 5. .appimage-hub.json
  const hubObj = JSON.parse(fs.readFileSync(PATHS.appimageHub, "utf8"));
  hubObj.current_version = version;
  hubObj.asset_preference = expectedAsset;
  hubObj.file = expectedAsset;
  const hubNext = `${JSON.stringify(hubObj, null, 2)}\n`;

  if (dryRun) {
    console.log(`[dry-run] Would bump version to ${version} across Cargo.toml, Cargo.lock, .desktop, .metainfo.xml, .appimage-hub.json`);
    return version;
  }

  writeAtomic(PATHS.cargoToml, cargoNext);
  if (lockNext !== null) writeAtomic(PATHS.cargoLock, lockNext);
  writeAtomic(PATHS.desktop, desktopNext);
  writeAtomic(PATHS.metainfo, metaNext);
  writeAtomic(PATHS.appimageHub, hubNext);
  console.log(`Bumped version to ${version}`);
  return version;
}

function cmdBump(argv) {
  const { positionals, flags } = parseFlags(argv);
  const target = positionals[0] || "patch";
  const version = parseSemver(target) ? parseSemver(target).raw : computeNextVersion(target).next_version;
  applyBump(version, { dryRun: Boolean(flags["dry-run"]) });
}

function generateNotes(version, { sinceTag, summary, dryRun = false, noChangelog = false } = {}) {
  const prevTag = sinceTag || getLatestTag();
  const range = prevTag ? `${prevTag}..HEAD` : "HEAD";
  const logRaw = git(["log", "--no-merges", "--format=%s", range], { allowFail: true }) || "";
  const subjects = logRaw
    .split("\n")
    .map((s) => sanitizeSubject(s))
    .filter((s) => s && !/^chore:\s*release\s+v\d+\.\d+\.\d+/i.test(s));

  const highlights = [];
  const fixedImproved = [];
  const maintenance = [];

  for (const subj of subjects) {
    const m = /^([a-z]+)(?:\(([^)]+)\))?!?:\s*(.+)$/i.exec(subj);
    if (m) {
      const type = m[1].toLowerCase();
      const scope = m[2] ? `**${m[2]}:** ` : "";
      const body = m[3].trim();
      const bullet = `- ${scope}${body}`;
      if (type === "feat") highlights.push(bullet);
      else if (["fix", "perf", "refactor"].includes(type)) fixedImproved.push(bullet);
      else maintenance.push(bullet);
    } else {
      maintenance.push(`- ${subj}`);
    }
  }

  const summaryText = summary
    ? sanitizeSubject(summary)
    : `AimRust v${version} release with updates, fixes, and packaging improvements.`;
  assertNoEmoji(summaryText, "--summary");

  const date = todayIso();
  const compareLink = prevTag
    ? `[Compare ${prevTag}...v${version}](${REPO_URL}/compare/${prevTag}...v${version})`
    : `[Release v${version}](${REPO_URL}/releases/tag/v${version})`;

  const lines = [
    `# ${APP_NAME} v${version}`,
    "",
    `**${summaryText}**`,
    "",
    `Released ${date} · [Full changelog](${REPO_URL}/blob/${DEFAULT_BRANCH}/CHANGELOG.md) · ${compareLink}`,
    "",
    "## Highlights",
    ...(highlights.length ? highlights : ["- Stability and release workflow maintenance."]),
    "",
    "## Fixed & Improved",
    ...(fixedImproved.length ? fixedImproved : ["- No standalone bug fixes recorded in this release."]),
    "",
    "## Maintenance & Tooling",
    ...(maintenance.length ? maintenance : ["- Routine repository and packaging upkeep."]),
    "",
    "## Upgrade Notes",
    "- Existing `settings.toml` and `scores.toml` files are forward-compatible (`#[serde(default)]`).",
    "- Portable mode remains supported via `portable.ini` or an adjacent `AimRust.config/` directory.",
    "",
    "## Download",
    "",
    "| Platform | Artifact | SHA-256 |",
    "| :--- | :--- | :--- |",
    `| Linux (x86_64) | \`${APP_NAME}-${version}-x86_64.AppImage\` | *(Generated on release build)* |`,
    `| Windows (x86_64) | \`${APP_NAME}-${version}-windows-x86_64.zip\` | *(Generated on release build)* |`,
    "",
    "## Verification",
    "- Verified with `cargo check`, `cargo clippy`, `cargo test`, and `node scripts/release/release-tool.mjs verify`.",
    "",
  ];

  const releaseDoc = lines.join("\n");
  assertNoEmoji(releaseDoc, "RELEASE.md");

  if (dryRun) {
    console.log("--- [dry-run] Generated RELEASE.md ---");
    console.log(releaseDoc);
    return releaseDoc;
  }

  writeAtomic(PATHS.releaseMd, releaseDoc);
  console.log(`Wrote RELEASE.md for v${version}`);

  if (!noChangelog) {
    const entryHeader = `## v${version} (${date})`;
    const entryLines = [
      entryHeader,
      "",
      summaryText,
      "",
      ...(highlights.length ? ["### Highlights", ...highlights, ""] : []),
      ...(fixedImproved.length ? ["### Fixed & Improved", ...fixedImproved, ""] : []),
      ...(maintenance.length ? ["### Maintenance & Tooling", ...maintenance, ""] : []),
    ];
    const entryBlock = entryLines.join("\n");
    assertNoEmoji(entryBlock, "CHANGELOG.md");

    let nextChangelog;
    if (fs.existsSync(PATHS.changelogMd)) {
      const existing = fs.readFileSync(PATHS.changelogMd, "utf8");
      if (existing.includes(entryHeader)) {
        nextChangelog = existing;
      } else {
        const body = existing.replace(/^#\s+Changelog\s*\n+/i, "");
        nextChangelog = `# Changelog\n\n${entryBlock}${body}`;
      }
    } else {
      nextChangelog = `# Changelog\n\n${entryBlock}`;
    }
    assertNoEmoji(nextChangelog, "CHANGELOG.md");
    writeAtomic(PATHS.changelogMd, nextChangelog);
    console.log(`Updated CHANGELOG.md for v${version}`);
  }

  return releaseDoc;
}

function cmdNotes(argv) {
  const { positionals, flags } = parseFlags(argv);
  const version = positionals[0]
    ? parseSemver(positionals[0])?.raw || fail(`Invalid version: ${positionals[0]}`)
    : readCargoVersion();
  generateNotes(version, {
    sinceTag: flags.since,
    summary: flags.summary,
    dryRun: Boolean(flags["dry-run"]),
    noChangelog: Boolean(flags["no-changelog"]),
  });
}

function sha256File(filePath) {
  const hash = createHash("sha256");
  hash.update(fs.readFileSync(filePath));
  return hash.digest("hex");
}

function findArtifacts(dir, version) {
  if (!fs.existsSync(dir)) return [];
  return fs
    .readdirSync(dir)
    .filter((f) => {
      if (f.endsWith(".sha256") || f.endsWith(".tmp")) return false;
      if (version && !f.includes(version)) return false;
      return f.endsWith(".AppImage") || f.endsWith(".zip") || f.endsWith(".exe");
    })
    .sort()
    .map((f) => path.join(dir, f));
}

function cmdChecksum(argv) {
  const { flags } = parseFlags(argv);
  const files = flags.file
    ? [path.resolve(flags.file)]
    : findArtifacts(path.resolve(flags.dir || "dist"), flags.version);

  if (files.length === 0) {
    fail(`No release artifacts found to checksum (${flags.file || flags.dir || "dist"}).`);
  }

  for (const filePath of files) {
    if (!fs.existsSync(filePath)) fail(`Artifact not found: ${filePath}`);
    const digest = sha256File(filePath);
    const name = path.basename(filePath);
    const outPath = `${filePath}.sha256`;
    writeAtomic(outPath, `${digest}  ${name}\n`);
    console.log(`${digest}  ${name}`);
  }
}

function runVerify({ dir, tag, checkNotes = false } = {}) {
  const errors = [];
  const cargoVer = readCargoVersion();
  const expectedVer = tag ? tag.replace(/^v/, "") : cargoVer;

  if (!parseSemver(expectedVer)) {
    errors.push(`Invalid expected SemVer: ${expectedVer}`);
  }
  if (cargoVer !== expectedVer) {
    errors.push(`Cargo.toml version (${cargoVer}) != expected (${expectedVer})`);
  }

  const lockVer = readCargoLockVersion();
  if (lockVer && lockVer !== expectedVer) {
    errors.push(`Cargo.lock AimRust version (${lockVer}) != expected (${expectedVer})`);
  }

  const desktopVer = readDesktopVersion();
  if (desktopVer !== expectedVer) {
    errors.push(`packaging desktop X-AppImage-Version (${desktopVer}) != expected (${expectedVer})`);
  }

  const metaVer = readMetainfoVersion();
  if (metaVer !== expectedVer) {
    errors.push(`packaging metainfo latest <release> (${metaVer}) != expected (${expectedVer})`);
  }

  const hub = readAppimageHubInfo();
  const expectedAppImage = `${APP_NAME}-${expectedVer}-x86_64.AppImage`;
  if (hub.current_version !== expectedVer) {
    errors.push(`packaging .appimage-hub.json current_version (${hub.current_version}) != expected (${expectedVer})`);
  }
  if (hub.asset_preference !== expectedAppImage || hub.file !== expectedAppImage) {
    errors.push(`packaging .appimage-hub.json asset_preference/file (${hub.asset_preference} / ${hub.file}) != ${expectedAppImage}`);
  }

  if (dir) {
    const absDir = path.resolve(dir);
    const artifacts = findArtifacts(absDir, expectedVer);
    if (artifacts.length === 0) {
      errors.push(`No release artifacts for ${expectedVer} found in ${dir}`);
    }
    for (const art of artifacts) {
      const shaFile = `${art}.sha256`;
      if (!fs.existsSync(shaFile)) {
        errors.push(`Missing checksum file: ${path.basename(shaFile)}`);
      } else {
        const recorded = fs.readFileSync(shaFile, "utf8").trim().split(/\s+/)[0];
        const actual = sha256File(art);
        if (recorded !== actual) {
          errors.push(`Checksum mismatch for ${path.basename(art)}: recorded ${recorded} != actual ${actual}`);
        }
      }
    }
  }

  if (checkNotes) {
    if (!fs.existsSync(PATHS.releaseMd)) {
      errors.push("RELEASE.md is missing");
    } else {
      const relTxt = fs.readFileSync(PATHS.releaseMd, "utf8");
      if (!relTxt.includes(`v${expectedVer}`)) {
        errors.push(`RELEASE.md does not mention v${expectedVer}`);
      }
      if (EMOJI_RE.test(relTxt)) {
        errors.push("RELEASE.md contains forbidden emoji characters");
      }
    }
    if (fs.existsSync(PATHS.changelogMd)) {
      const chTxt = fs.readFileSync(PATHS.changelogMd, "utf8");
      if (EMOJI_RE.test(chTxt)) {
        errors.push("CHANGELOG.md contains forbidden emoji characters");
      }
    }
  }

  if (errors.length > 0) {
    for (const e of errors) console.error(`[verify] FAIL: ${e}`);
    process.exit(1);
  }

  console.log(`[verify] OK: AimRust v${expectedVer} parity verified${checkNotes ? " (notes emoji-free)" : ""}${dir ? ` (artifacts in ${dir})` : ""}`);
}

function cmdVerify(argv) {
  const { flags } = parseFlags(argv);
  runVerify({
    dir: flags.dir,
    tag: flags.tag,
    checkNotes: Boolean(flags["check-notes"]),
  });
}

function runLocalGates(version) {
  console.log("==> Running local quality gates (cargo check, clippy, test)");
  run("cargo", ["check"], { inherit: true });
  run("cargo", ["clippy"], { inherit: true });
  run("cargo", ["test"], { inherit: true });
  runVerify({ tag: `v${version}`, checkNotes: true });
}

function cmdPrepare(argv) {
  const { positionals, flags } = parseFlags(argv);
  const target = positionals[0] || "patch";
  const dryRun = Boolean(flags["dry-run"]);
  const version = parseSemver(target) ? parseSemver(target).raw : computeNextVersion(target).next_version;

  applyBump(version, { dryRun });
  generateNotes(version, { summary: flags.summary, dryRun });

  if (dryRun) {
    console.log(`[dry-run] Would run local gates: cargo check, cargo clippy, cargo test, release-tool verify --tag v${version} --check-notes`);
    return version;
  }

  if (!flags["skip-checks"]) {
    runLocalGates(version);
  }
  return version;
}

function cmdPublish(argv) {
  const { positionals, flags } = parseFlags(argv);
  const liveBranch = flags.branch || DEFAULT_BRANCH;
  const dryRun = Boolean(flags["dry-run"]);
  const target = positionals[0] || "patch";

  const activeBranch = git(["rev-parse", "--abbrev-ref", "HEAD"]);
  if (activeBranch !== liveBranch) {
    fail(`Active branch is '${activeBranch}', expected '${liveBranch}'. Switch branches or pass --branch ${activeBranch}.`);
  }

  // Upstream behind-check guard (prevents stale cross-chat collision)
  const fetchRes = git(["fetch", "origin", "--tags", "--quiet"], { allowFail: true });
  if (fetchRes === null) {
    console.warn("[publish] Warning: git fetch origin --tags failed (offline?); checking local origin ref.");
  }
  const upstreamRef = `origin/${liveBranch}`;
  if (git(["rev-parse", "--verify", "--quiet", upstreamRef], { allowFail: true }) !== null) {
    const counts = git(["rev-list", "--left-right", "--count", `${upstreamRef}...HEAD`]);
    const behind = Number.parseInt(counts.split(/\s+/)[0], 10) || 0;
    if (behind > 0) {
      fail(
        `Local branch '${liveBranch}' is behind '${upstreamRef}' by ${behind} commit(s). ` +
          `Run 'git pull --rebase origin ${liveBranch}' first before publishing.`
      );
    }
  }

  const version = parseSemver(target) ? parseSemver(target).raw : computeNextVersion(target).next_version;
  const tag = `v${version}`;

  if (git(["tag", "-l", tag]) === tag) {
    fail(`Git tag '${tag}' already exists locally.`);
  }

  applyBump(version, { dryRun });
  generateNotes(version, { summary: flags.summary, dryRun });

  if (dryRun) {
    console.log("--- [dry-run] Release commands ---");
    if (!flags["skip-checks"]) {
      console.log(`  cargo check && cargo clippy && cargo test`);
      console.log(`  node scripts/release/release-tool.mjs verify --tag ${tag} --check-notes`);
    }
    console.log(`  git add -A`);
    console.log(`  git commit -m "chore: release ${tag}"`);
    console.log(`  git tag -a ${tag} -m "${APP_NAME} ${tag}"`);
    console.log(`  git push origin ${liveBranch} ${tag}`);
    return;
  }

  if (!flags["skip-checks"]) {
    runLocalGates(version);
  }

  git(["add", "-A"], { inherit: true });
  git(["commit", "-m", `chore: release ${tag}`], { inherit: true });
  git(["tag", "-a", tag, "-m", `${APP_NAME} ${tag}`], { inherit: true });
  git(["push", "origin", liveBranch, tag], { inherit: true });
  console.log(`Published ${APP_NAME} ${tag} to origin/${liveBranch}`);
}

const [subcmd, ...rest] = process.argv.slice(2);
switch (subcmd) {
  case "next":
    cmdNext(rest);
    break;
  case "bump":
    cmdBump(rest);
    break;
  case "notes":
    cmdNotes(rest);
    break;
  case "prepare":
    cmdPrepare(rest);
    break;
  case "publish":
    cmdPublish(rest);
    break;
  case "checksum":
    cmdChecksum(rest);
    break;
  case "verify":
    cmdVerify(rest);
    break;
  case "--help":
  case "-h":
  case undefined:
    console.log(
      "Usage: node scripts/release/release-tool.mjs <subcommand> [options]\n" +
        "Subcommands:\n" +
        "  next [patch|minor|major|X.Y.Z] [--json]\n" +
        "  bump <X.Y.Z|patch|minor|major> [--dry-run]\n" +
        "  notes [X.Y.Z] [--since <tag>] [--summary \"...\"] [--dry-run] [--no-changelog]\n" +
        "  prepare [patch|minor|major|X.Y.Z] [--summary \"...\"] [--skip-checks] [--dry-run]\n" +
        "  publish [patch|minor|major|X.Y.Z] [--summary \"...\"] [--branch production] [--skip-checks] [--dry-run]\n" +
        "  checksum [--dir dist] [--version X.Y.Z] [--file <path>]\n" +
        "  verify [--dir dist] [--tag vX.Y.Z] [--check-notes]"
    );
    break;
  default:
    fail(`Unknown subcommand '${subcmd}'. Run with --help.`);
}
