'use strict';

// Checks documentation without compiling Rust:
// - conflict-markers across every tracked text file (Error)
// - decision-ids: unique definitions in docs/tech/decisions.md (Error) and
//   known references in AGENTS.md and docs/**/*.md (Warning)
// - links: relative inline and reference targets in README.md, AGENTS.md and
//   docs/**/*.md excluding docs/site/src/ (Error; anchors are not checked)

const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const ROOT_FILES = new Set(['README.md', 'AGENTS.md']);
const SITE_PAGES = 'docs/site/src/';
const DECISIONS_FILE = 'docs/tech/decisions.md';
const AGENTS_FILE = 'AGENTS.md';
const MARKER_WIDTH = 7;
const UTF8_DECODER = new TextDecoder('utf-8', { fatal: true });

function splitLines(text) {
  if (text.length === 0) {
    return [];
  }
  const lines = text.split(/\r?\n/);
  if (lines[lines.length - 1] === '') {
    lines.pop();
  }
  return lines;
}

function markerChar(line) {
  const first = line[0];
  if (first !== '<' && first !== '=' && first !== '>') {
    return null;
  }
  const prefix = first.repeat(MARKER_WIDTH);
  if (!line.startsWith(prefix)) {
    return null;
  }
  const rest = line.slice(MARKER_WIDTH);
  if (first === '=') {
    return rest.trim().length === 0 ? first : null;
  }
  return rest.length === 0 || rest.startsWith(' ') ? first : null;
}

function checkConflictMarkers(file, text) {
  let inConflict = false;
  const findings = [];
  const lines = splitLines(text);
  for (let index = 0; index < lines.length; index += 1) {
    const ch = markerChar(lines[index]);
    let flagged = false;
    if (ch === '<') {
      inConflict = true;
      flagged = true;
    } else if (ch === '>') {
      inConflict = false;
      flagged = true;
    } else if (ch === '=') {
      flagged = inConflict;
    }
    if (flagged) {
      findings.push({
        rule: 'conflict-markers',
        severity: 'ERROR',
        file,
        line: index + 1,
        message: 'leftover git conflict marker',
      });
    }
  }
  return findings;
}

function isDecisionId(value) {
  return /^[RTD]-[0-9]+$/.test(value);
}

function definitionId(line) {
  const trimmed = line.trimStart();
  let candidate = '';
  if (trimmed.startsWith('|')) {
    const bar = trimmed.indexOf('|', 1);
    if (bar === -1) {
      return null;
    }
    candidate = trimmed.slice(1, bar).trim();
  } else if (trimmed.startsWith('#')) {
    const withoutHashes = trimmed.replace(/^#+/, '');
    if (!withoutHashes.startsWith(' ')) {
      return null;
    }
    candidate = withoutHashes.trimStart().split(/\s+/)[0] || '';
  } else {
    return null;
  }
  return isDecisionId(candidate) ? candidate : null;
}

function isReferenceSource(file) {
  return file === AGENTS_FILE || (file.startsWith('docs/') && file.endsWith('.md'));
}

function isWordChar(code) {
  return (
    (code >= 48 && code <= 57) ||
    (code >= 65 && code <= 90) ||
    (code >= 97 && code <= 122) ||
    code === 95
  );
}

function decisionReferences(line) {
  const found = [];
  for (let start = 0; start < line.length; start += 1) {
    const ch = line[start];
    if ((ch !== 'R' && ch !== 'T' && ch !== 'D') || line[start + 1] !== '-') {
      continue;
    }
    if (start > 0 && isWordChar(line.charCodeAt(start - 1))) {
      continue;
    }
    let end = start + 2;
    while (end < line.length && line.charCodeAt(end) >= 48 && line.charCodeAt(end) <= 57) {
      end += 1;
    }
    const digits = end - (start + 2);
    const bounded = end >= line.length || !isWordChar(line.charCodeAt(end));
    if (digits > 0 && bounded) {
      found.push(line.slice(start, end));
    }
  }
  return found;
}

function checkDecisionIds(files) {
  const findings = [];
  const known = new Map();
  const decisions = files.find((item) => item.file === DECISIONS_FILE);
  if (decisions) {
    const lines = splitLines(decisions.text);
    for (let index = 0; index < lines.length; index += 1) {
      const id = definitionId(lines[index]);
      if (!id) {
        continue;
      }
      if (known.has(id)) {
        findings.push({
          rule: 'decision-ids',
          severity: 'ERROR',
          file: DECISIONS_FILE,
          line: index + 1,
          message: `duplicate decision ID ${id}, first defined at line ${known.get(id)}`,
        });
      } else {
        known.set(id, index + 1);
      }
    }
  }
  for (const item of files) {
    if (!isReferenceSource(item.file)) {
      continue;
    }
    const lines = splitLines(item.text);
    for (let index = 0; index < lines.length; index += 1) {
      for (const id of decisionReferences(lines[index])) {
        if (!known.has(id)) {
          findings.push({
            rule: 'decision-ids',
            severity: 'WARNING',
            file: item.file,
            line: index + 1,
            message: `reference to unknown decision ${id}`,
          });
        }
      }
    }
  }
  return findings;
}

function isLinkChecked(file) {
  return (
    ROOT_FILES.has(file) ||
    (file.startsWith('docs/') && file.endsWith('.md') && !file.startsWith(SITE_PAGES))
  );
}

function stripCodeSpans(line) {
  return line
    .split('`')
    .filter((_, index) => index % 2 === 0)
    .join('');
}

function cleanTarget(raw) {
  const trimmed = raw.trim();
  if (trimmed.startsWith('<')) {
    const end = trimmed.indexOf('>');
    return end === -1 ? trimmed.slice(1) : trimmed.slice(1, end);
  }
  return trimmed.split(/\s+/)[0] || '';
}

function linkTargets(text) {
  const targets = [];
  let fenced = false;
  const lines = splitLines(text);
  for (let index = 0; index < lines.length; index += 1) {
    const start = lines[index].trimStart();
    if (start.startsWith('```') || start.startsWith('~~~')) {
      fenced = !fenced;
      continue;
    }
    if (fenced) {
      continue;
    }
    const stripped = stripCodeSpans(lines[index]);
    for (let offset = 0; ; ) {
      const at = stripped.indexOf('](', offset);
      if (at === -1) {
        break;
      }
      const rest = stripped.slice(at + 2);
      const end = rest.indexOf(')');
      if (end !== -1) {
        targets.push([index + 1, cleanTarget(rest.slice(0, end))]);
      }
      offset = at + 2;
    }
    if (start.startsWith('[')) {
      const colon = start.indexOf(']:');
      if (colon !== -1) {
        targets.push([index + 1, cleanTarget(start.slice(colon + 2))]);
      }
    }
  }
  return targets;
}

function hasScheme(target) {
  const colon = target.indexOf(':');
  if (colon <= 0) {
    return false;
  }
  return /^[A-Za-z0-9+.-]+$/.test(target.slice(0, colon));
}

function localPath(target) {
  if (!target || target.startsWith('#') || target.startsWith('/')) {
    return null;
  }
  if (target.includes('{{') || hasScheme(target)) {
    return null;
  }
  const clean = target.split(/[?#]/, 1)[0];
  return clean ? clean.replace(/%20/g, ' ') : null;
}

function brokenLinks(file, text, exists) {
  const folder = path.posix.dirname(file);
  const findings = [];
  for (const [line, target] of linkTargets(text)) {
    const relative = localPath(target);
    if (relative === null) {
      continue;
    }
    const joined = folder === '.' ? relative : `${folder}/${relative}`;
    const resolved = path.posix.normalize(joined);
    if (!exists(resolved)) {
      findings.push({
        rule: 'links',
        severity: 'ERROR',
        file,
        line,
        message: `broken relative link \`${target}\``,
      });
    }
  }
  return findings;
}

function readTrackedTexts(root) {
  const result = spawnSync('git', ['ls-files', '-z'], {
    cwd: root,
    maxBuffer: 64 * 1024 * 1024,
  });
  if (result.error || result.status !== 0) {
    throw new Error(`git ls-files failed (status ${result.status})`);
  }
  const files = [];
  for (const entry of result.stdout.toString('utf8').split('\0')) {
    if (!entry) {
      continue;
    }
    const full = path.join(root, entry);
    let bytes;
    try {
      bytes = fs.readFileSync(full);
    } catch (error) {
      if (error.code === 'ENOENT') {
        continue;
      }
      throw error;
    }
    if (bytes.includes(0)) {
      continue;
    }
    try {
      files.push({ file: entry, text: UTF8_DECODER.decode(bytes) });
    } catch {
      continue;
    }
  }
  return files;
}

function checkRepository(root) {
  const texts = readTrackedTexts(root);
  const findings = [];
  for (const item of texts) {
    findings.push(...checkConflictMarkers(item.file, item.text));
  }
  findings.push(...checkDecisionIds(texts));
  for (const item of texts) {
    if (!isLinkChecked(item.file)) {
      continue;
    }
    findings.push(
      ...brokenLinks(item.file, item.text, (target) => fs.existsSync(path.join(root, target))),
    );
  }
  return findings;
}

function main() {
  const findings = checkRepository(process.cwd());
  let errors = 0;
  for (const finding of findings) {
    console.log(`${finding.severity} ${finding.rule} ${finding.file}:${finding.line} ${finding.message}`);
    if (finding.severity === 'ERROR') {
      errors += 1;
    }
  }
  if (errors > 0) {
    console.error(`error: docs check found ${errors} error(s)`);
    process.exitCode = 1;
  }
}

if (require.main === module) {
  main();
}

module.exports = {
  brokenLinks,
  checkConflictMarkers,
  checkDecisionIds,
  checkRepository,
  isLinkChecked,
};
