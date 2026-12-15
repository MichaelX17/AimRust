#!/usr/bin/env node
// Zero-dependency Cross-Chat Change & Sync Catcher for AimRust.
// Usage: node scripts/dev/sync-check.mjs [--fetch] [--mark] [--json] [--strict]

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";

const args = new Set(process.argv.slice(2));
const DO_FETCH = args.has("--fetch");
const DO_MARK = args.has("--mark");
const JSON_OUT = args.has("--json");
const STRICT = args.has("--strict");

if (args.has("--help") || args.has("-h")) {
  console.log(
    "Usage: node scripts/dev/sync-check.mjs [--fetch] [--mark] [--json] [--strict]\n" +
      "  --fetch   Fetch origin & tags before checking upstream sync\n" +
      "  --mark    Save current HEAD & working-tree digest to .git/ai-sync-checkpoint.json\n" +
      "  --json    Output machine-readable JSON\n" +
      "  --strict  Exit 1 if behind upstream, unpushed commits exist, or working tree is dirty"
  );
  process.exit(0);
}

function git(gitArgs, { allowFail = false } = {}) {
  try {
    return execFileSync("git", gitArgs, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
    }).trimEnd();
  } catch (err) {
    if (allowFail) return null;
    const msg = (err.stderr || err.message || "").toString().trim();
    throw new Error(`git ${gitArgs.join(" ")} failed: ${msg}`);
  }
}

const repoRoot = git(["rev-parse", "--show-toplevel"]);
process.chdir(repoRoot);

const gitDirRaw = git(["rev-parse", "--git-dir"]);
const gitDir = path.isAbsolute(gitDirRaw)
  ? gitDirRaw
  : path.join(repoRoot, gitDirRaw);
const checkpointPath = path.join(gitDir, "ai-sync-checkpoint.json");

let fetchWarning = null;
if (DO_FETCH) {
  const res = git(["fetch", "origin", "--tags", "--quiet"], { allowFail: true });
  if (res === null) {
    fetchWarning = "git fetch origin --tags failed (offline or remote unreachable)";
  }
}

const branch = git(["rev-parse", "--abbrev-ref", "HEAD"]);
const head = git(["rev-parse", "HEAD"]);
const headShort = head.slice(0, 7);

// 1. Upstream sync
const upstreamRef = `origin/${branch}`;
const hasUpstream =
  git(["rev-parse", "--verify", "--quiet", upstreamRef], { allowFail: true }) !==
  null;

let ahead = 0;
let behind = 0;
let incomingCommits = [];
let unpushedCommits = [];

if (hasUpstream) {
  const counts = git(
    ["rev-list", "--left-right", "--count", `${upstreamRef}...HEAD`],
    { allowFail: true }
  );
  if (counts) {
    const [b, a] = counts.split(/\s+/).map((n) => Number.parseInt(n, 10) || 0);
    behind = b;
    ahead = a;
  }
  if (behind > 0) {
    const raw = git(
      ["log", "--oneline", "--no-decorate", `HEAD..${upstreamRef}`],
      { allowFail: true }
    );
    incomingCommits = raw ? raw.split("\n").filter(Boolean) : [];
  }
  if (ahead > 0) {
    const raw = git(
      ["log", "--oneline", "--no-decorate", `${upstreamRef}..HEAD`],
      { allowFail: true }
    );
    unpushedCommits = raw ? raw.split("\n").filter(Boolean) : [];
  }
}

// 2. Commits since latest release tag
const tagsRaw = git(["tag", "-l", "v*", "--sort=-v:refname"], {
  allowFail: true,
});
const latestTag = tagsRaw ? tagsRaw.split("\n").filter(Boolean)[0] || null : null;
let commitsSinceTag = [];
if (latestTag) {
  const raw = git(["log", "--oneline", "--no-decorate", `${latestTag}..HEAD`], {
    allowFail: true,
  });
  commitsSinceTag = raw ? raw.split("\n").filter(Boolean) : [];
}

// 3. Working tree status & digest
const statusRaw = git(["status", "--short"], { allowFail: true }) || "";
const dirtyFiles = statusRaw ? statusRaw.split("\n").filter(Boolean) : [];
const diffStat = git(["diff", "--stat", "HEAD"], { allowFail: true }) || "";
const treeDigest = createHash("sha256")
  .update(`${head}\n${statusRaw}\n${diffStat}`)
  .digest("hex")
  .slice(0, 16);

// 4. Checkpoint comparison
let prevCheckpoint = null;
if (fs.existsSync(checkpointPath)) {
  try {
    prevCheckpoint = JSON.parse(fs.readFileSync(checkpointPath, "utf8"));
  } catch {
    prevCheckpoint = null;
  }
}

let commitsSinceCheckpoint = [];
let workingTreeChangedSinceCheckpoint = false;
if (prevCheckpoint && prevCheckpoint.head) {
  if (prevCheckpoint.head !== head) {
    const raw = git(
      ["log", "--oneline", "--no-decorate", `${prevCheckpoint.head}..HEAD`],
      { allowFail: true }
    );
    commitsSinceCheckpoint = raw ? raw.split("\n").filter(Boolean) : [];
  }
  workingTreeChangedSinceCheckpoint =
    prevCheckpoint.tree_digest !== treeDigest;
}

if (DO_MARK) {
  const nextCheckpoint = {
    branch,
    head,
    tree_digest: treeDigest,
    marked_at: new Date().toISOString(),
  };
  fs.writeFileSync(
    checkpointPath,
    `${JSON.stringify(nextCheckpoint, null, 2)}\n`,
    "utf8"
  );
}

// 5. Architecture map drift (src/**/*.rs not covered in docs/ARCHITECTURE_MAP.md)
function walkRsFiles(dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walkRsFiles(full, out);
    } else if (entry.isFile() && entry.name.endsWith(".rs")) {
      out.push(path.relative(repoRoot, full).split(path.sep).join("/"));
    }
  }
  return out;
}

const archMapPath = path.join(repoRoot, "docs", "ARCHITECTURE_MAP.md");
const archMapContent = fs.existsSync(archMapPath)
  ? fs.readFileSync(archMapPath, "utf8")
  : "";

const srcFiles = walkRsFiles(path.join(repoRoot, "src")).sort();
const unmappedSrcFiles = srcFiles.filter((relPath) => {
  if (archMapContent.includes(relPath)) return false;
  // Also allow explicit directory-level coverage at depth >= 3 (e.g., src/tasks/gridshot/ or src/core/ui/menu/)
  const parts = relPath.split("/");
  if (parts.length >= 4) {
    for (let depth = 3; depth < parts.length; depth += 1) {
      const dirPrefix = `${parts.slice(0, depth).join("/")}/`;
      if (archMapContent.includes(dirPrefix)) return false;
    }
  }
  // Ignore template directory
  if (relPath.startsWith("src/tasks/_template/")) return false;
  return true;
});

const report = {
  branch,
  head,
  upstream: hasUpstream ? upstreamRef : null,
  ahead,
  behind,
  incoming_commits: incomingCommits,
  unpushed_commits: unpushedCommits,
  latest_tag: latestTag,
  commits_since_tag: commitsSinceTag,
  dirty_files: dirtyFiles,
  tree_digest: treeDigest,
  checkpoint: prevCheckpoint
    ? {
        previous_head: prevCheckpoint.head,
        marked_at: prevCheckpoint.marked_at || null,
        commits_since_checkpoint: commitsSinceCheckpoint,
        working_tree_changed: workingTreeChangedSinceCheckpoint,
        updated: DO_MARK,
      }
    : {
        previous_head: null,
        marked_at: null,
        commits_since_checkpoint: [],
        working_tree_changed: false,
        updated: DO_MARK,
      },
  unmapped_src_files: unmappedSrcFiles,
  fetch_warning: fetchWarning,
};

if (JSON_OUT) {
  console.log(JSON.stringify(report, null, 2));
} else {
  console.log(`Sync Check — ${branch} @ ${headShort} (digest ${treeDigest})`);
  if (fetchWarning) {
    console.log(`  [warn] ${fetchWarning}`);
  }

  // Upstream
  if (!hasUpstream) {
    console.log(`  Upstream: none (${upstreamRef} not found)`);
  } else if (behind === 0 && ahead === 0) {
    console.log(`  Upstream (${upstreamRef}): in sync`);
  } else {
    console.log(`  Upstream (${upstreamRef}): ahead ${ahead}, behind ${behind}`);
    if (behind > 0) {
      console.log(
        `  [!] Incoming remote commits (run: git pull --rebase origin ${branch}):`
      );
      for (const c of incomingCommits.slice(0, 10)) console.log(`      ${c}`);
    }
    if (ahead > 0) {
      console.log(`  Unpushed local commits (${ahead}):`);
      for (const c of unpushedCommits.slice(0, 10)) console.log(`      ${c}`);
    }
  }

  // Latest release tag
  if (!latestTag) {
    console.log("  Release tag: none (no v* tags yet)");
  } else {
    console.log(
      `  Release tag: ${latestTag} (+${commitsSinceTag.length} commit${commitsSinceTag.length === 1 ? "" : "s"})`
    );
  }

  // Checkpoint
  if (!prevCheckpoint) {
    console.log(
      DO_MARK
        ? "  Checkpoint: initialized (.git/ai-sync-checkpoint.json)"
        : "  Checkpoint: none (run with --mark to set)"
    );
  } else {
    const cCount = commitsSinceCheckpoint.length;
    const wtState = workingTreeChangedSinceCheckpoint ? "changed" : "unchanged";
    console.log(
      `  Checkpoint (${prevCheckpoint.head.slice(0, 7)}): +${cCount} commit(s), working tree ${wtState}${DO_MARK ? " [updated]" : ""}`
    );
    for (const c of commitsSinceCheckpoint.slice(0, 10)) {
      console.log(`      ${c}`);
    }
  }

  // Dirty files
  if (dirtyFiles.length === 0) {
    console.log("  Working tree: clean");
  } else {
    console.log(`  Working tree: ${dirtyFiles.length} modified/untracked file(s)`);
    for (const line of dirtyFiles.slice(0, 25)) console.log(`      ${line}`);
    if (dirtyFiles.length > 25) {
      console.log(`      ... and ${dirtyFiles.length - 25} more`);
    }
  }

  // Architecture drift
  if (unmappedSrcFiles.length === 0) {
    console.log("  Architecture map: in sync");
  } else {
    console.log(
      `  Architecture map drift: ${unmappedSrcFiles.length} unmapped file(s) in src/`
    );
    for (const f of unmappedSrcFiles.slice(0, 15)) console.log(`      ${f}`);
    if (unmappedSrcFiles.length > 15) {
      console.log(`      ... and ${unmappedSrcFiles.length - 15} more`);
    }
  }
}

if (STRICT && (behind > 0 || ahead > 0 || dirtyFiles.length > 0)) {
  process.exit(1);
}
