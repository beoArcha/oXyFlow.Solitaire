'use strict';

// Classifies whether a pull request changes only documentation that no Rust
// build or test depends on, sharing path rules with xtask/src/affected.rs via
// docs-only.json. Fails safe (docs=false) on empty diffs, deletions, renames,
// copies, unknown paths, or any git error.

const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const RULES_PATH = path.join(__dirname, 'docs-only.json');

function loadRules(rulesPath = RULES_PATH) {
  return JSON.parse(fs.readFileSync(rulesPath, 'utf8'));
}

function isAllTrigger(rules, filePath) {
  if (
    rules.all_exempt_files.includes(filePath) ||
    rules.all_exempt_prefixes.some((prefix) => filePath.startsWith(prefix))
  ) {
    return false;
  }
  const slash = filePath.lastIndexOf('/');
  const fileName = slash === -1 ? filePath : filePath.slice(slash + 1);
  return (
    rules.all_file_names.includes(fileName) ||
    rules.all_prefixes.some((prefix) => filePath.startsWith(prefix))
  );
}

function isDocsOnlyPath(rules, filePath) {
  if (!filePath || filePath.includes('\0') || filePath.includes('\\')) {
    return false;
  }
  if (isAllTrigger(rules, filePath)) {
    return false;
  }
  if (
    rules.exclude_files.includes(filePath) ||
    rules.exclude_prefixes.some((prefix) => filePath.startsWith(prefix))
  ) {
    return false;
  }
  return (
    rules.include_files.includes(filePath) ||
    rules.include_prefixes.some((prefix) => filePath.startsWith(prefix)) ||
    rules.include_suffixes.some((suffix) => filePath.endsWith(suffix))
  );
}

function parseNameStatusZ(buffer) {
  const tokens = buffer.toString('utf8').split('\0');
  if (tokens.length > 0 && tokens[tokens.length - 1] === '') {
    tokens.pop();
  }
  const entries = [];
  for (let index = 0; index < tokens.length; ) {
    const status = tokens[index];
    index += 1;
    if (!status) {
      return null;
    }
    if (status.startsWith('R') || status.startsWith('C')) {
      const oldPath = tokens[index];
      const newPath = tokens[index + 1];
      index += 2;
      if (oldPath === undefined || newPath === undefined) {
        return null;
      }
      entries.push({ status, paths: [oldPath, newPath] });
    } else {
      const filePath = tokens[index];
      index += 1;
      if (filePath === undefined) {
        return null;
      }
      entries.push({ status, paths: [filePath] });
    }
  }
  return entries;
}

function classifyEntries(rules, entries) {
  if (!Array.isArray(entries) || entries.length === 0) {
    return { docs: false, reason: 'empty or invalid diff' };
  }
  for (const entry of entries) {
    if (entry.status !== 'A' && entry.status !== 'M') {
      return {
        docs: false,
        reason: `status ${entry.status} on ${entry.paths.join(' -> ')}`,
      };
    }
    for (const filePath of entry.paths) {
      if (!isDocsOnlyPath(rules, filePath)) {
        return { docs: false, reason: `non-docs path: ${filePath}` };
      }
    }
  }
  return { docs: true, reason: `${entries.length} documentation file(s)` };
}

function detectFromGit(rules, baseRef, cwd = process.cwd()) {
  if (!baseRef || baseRef.startsWith('-')) {
    return { docs: false, reason: `invalid base ref: ${String(baseRef)}` };
  }
  const mergeBaseResult = spawnSync('git', ['merge-base', baseRef, 'HEAD'], {
    cwd,
    encoding: 'utf8',
  });
  if (mergeBaseResult.error || mergeBaseResult.status !== 0) {
    return {
      docs: false,
      reason: `git merge-base ${baseRef} HEAD failed (status ${mergeBaseResult.status})`,
    };
  }
  const mergeBase = mergeBaseResult.stdout.trim();
  if (!mergeBase) {
    return { docs: false, reason: `empty merge base for ${baseRef}` };
  }
  const diffResult = spawnSync(
    'git',
    ['diff', '--name-status', '--no-renames', '-z', mergeBase, 'HEAD'],
    { cwd, maxBuffer: 64 * 1024 * 1024 },
  );
  if (diffResult.error || diffResult.status !== 0) {
    return {
      docs: false,
      reason: `git diff failed (status ${diffResult.status})`,
    };
  }
  const entries = parseNameStatusZ(diffResult.stdout);
  if (entries === null) {
    return { docs: false, reason: 'malformed git diff output' };
  }
  return classifyEntries(rules, entries);
}

function parseStdinLines(text) {
  const lines = text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
  return lines.map((line) => {
    const parts = line.split('\t');
    if (parts.length === 1) {
      return { status: 'M', paths: [parts[0]] };
    }
    return { status: parts[0], paths: parts.slice(1) };
  });
}

function writeOutput(result) {
  const line = `docs=${result.docs ? 'true' : 'false'}`;
  console.log(line);
  if (!result.docs) {
    console.error(`detect-docs-only: full check (${result.reason})`);
  } else {
    console.error(`detect-docs-only: docs only (${result.reason})`);
  }
  const outputFile = process.env.GITHUB_OUTPUT;
  if (outputFile) {
    fs.appendFileSync(outputFile, `${line}\n`, 'utf8');
  }
}

function main(argv) {
  const rules = loadRules();
  if (argv.length === 2 && argv[0] === '--base') {
    writeOutput(detectFromGit(rules, argv[1]));
    return;
  }
  if (argv.length === 1 && argv[0] === '--stdin') {
    const text = fs.readFileSync(0, 'utf8');
    writeOutput(classifyEntries(rules, parseStdinLines(text)));
    return;
  }
  console.error('usage: node detect.js --base <ref> | --stdin');
  process.exit(2);
}

if (require.main === module) {
  main(process.argv.slice(2));
}

module.exports = {
  classifyEntries,
  detectFromGit,
  isAllTrigger,
  isDocsOnlyPath,
  loadRules,
  parseNameStatusZ,
};
