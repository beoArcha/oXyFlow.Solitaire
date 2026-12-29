'use strict';

const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test } = require('node:test');
const {
  classifyEntries,
  detectFromGit,
  loadRules,
  parseNameStatusZ,
} = require('./detect.js');

const rules = loadRules();

function git(cwd, args) {
  const result = spawnSync('git', args, { cwd, encoding: 'utf8' });
  assert.equal(result.status, 0, `git ${args.join(' ')} failed: ${result.stderr}`);
  return result.stdout.trim();
}

function write(cwd, relative, content) {
  const full = path.join(cwd, relative);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, content, 'utf8');
}

function initRepo() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'oxysol-detect-docs-'));
  git(dir, ['init', '-b', 'main']);
  git(dir, ['config', 'user.email', 'test@example.invalid']);
  git(dir, ['config', 'user.name', 'Test']);
  write(dir, 'docs/guide.md', '# Guide\n');
  write(dir, 'crates/core/src/lib.rs', 'pub fn f() {}\n');
  git(dir, ['add', '.']);
  git(dir, ['commit', '-m', 'base']);
  git(dir, ['checkout', '-b', 'pr']);
  return dir;
}

test('decision table for classifyEntries', () => {
  const cases = [
    {
      name: 'docs only',
      entries: [
        { status: 'M', paths: ['docs/tech/workflow.md'] },
        { status: 'A', paths: ['docs/task_list/phase-10.md'] },
        { status: 'M', paths: ['README.md'] },
        { status: 'M', paths: ['crates/core/README.md'] },
        { status: 'M', paths: ['LICENSE'] },
        { status: 'M', paths: ['.github/pull_request_template.md'] },
        { status: 'M', paths: ['assets/audio/README.md'] },
        { status: 'A', paths: ['docs/tech/diagram.svg'] },
      ],
      expected: true,
    },
    {
      name: 'docs plus code',
      entries: [
        { status: 'M', paths: ['docs/tech/workflow.md'] },
        { status: 'M', paths: ['crates/core/src/lib.rs'] },
      ],
      expected: false,
    },
    {
      name: 'rename out of code (R100)',
      entries: [{ status: 'R100', paths: ['crates/core/src/lib.rs', 'docs/lib.md'] }],
      expected: false,
    },
    {
      name: 'rename out of code (no-renames D+A)',
      entries: [
        { status: 'D', paths: ['crates/core/src/lib.rs'] },
        { status: 'A', paths: ['docs/lib.md'] },
      ],
      expected: false,
    },
    {
      name: 'rename docs to docs fails safe',
      entries: [
        { status: 'D', paths: ['docs/old.md'] },
        { status: 'A', paths: ['docs/new.md'] },
      ],
      expected: false,
    },
    {
      name: 'delete markdown file fails safe',
      entries: [{ status: 'D', paths: ['docs/old.md'] }],
      expected: false,
    },
    {
      name: 'empty diff fails safe',
      entries: [],
      expected: false,
    },
    {
      name: 'docs/site page is not docs-only',
      entries: [{ status: 'M', paths: ['docs/site/src/en-US/intro.md'] }],
      expected: false,
    },
    {
      name: 'docs/site config is not docs-only',
      entries: [{ status: 'M', paths: ['docs/site/book.toml'] }],
      expected: false,
    },
    {
      name: 'docs/tech/curated-seeds.md read by Rust tests',
      entries: [{ status: 'M', paths: ['docs/tech/curated-seeds.md'] }],
      expected: false,
    },
    {
      name: 'dev/scenarios/README.md read by Rust test',
      entries: [{ status: 'M', paths: ['dev/scenarios/README.md'] }],
      expected: false,
    },
    {
      name: 'assets/fonts/NOTICE.md read by Rust test',
      entries: [{ status: 'M', paths: ['assets/fonts/NOTICE.md'] }],
      expected: false,
    },
    {
      name: 'assets/snapshot/guide.md included by Rust',
      entries: [{ status: 'M', paths: ['assets/snapshot/guide.md'] }],
      expected: false,
    },
    {
      name: 'unknown path is not docs-only',
      entries: [
        { status: 'M', paths: ['README.md'] },
        { status: 'M', paths: ['.gitignore'] },
      ],
      expected: false,
    },
    {
      name: 'workflow file is not docs-only',
      entries: [{ status: 'M', paths: ['.github/workflows/pr.yml'] }],
      expected: false,
    },
  ];
  for (const item of cases) {
    const result = classifyEntries(rules, item.entries);
    assert.equal(result.docs, item.expected, `${item.name}: ${result.reason}`);
  }
});

test('parseNameStatusZ parses normal and rename entries and rejects truncated input', () => {
  const buf = Buffer.from('M\0docs/a.md\0R100\0src/old.rs\0docs/new.md\0');
  assert.deepEqual(parseNameStatusZ(buf), [
    { status: 'M', paths: ['docs/a.md'] },
    { status: 'R100', paths: ['src/old.rs', 'docs/new.md'] },
  ]);
  assert.equal(parseNameStatusZ(Buffer.from('M\0')), null);
  assert.equal(parseNameStatusZ(Buffer.from('R100\0a.rs\0')), null);
});

test('detectFromGit handles docs-only, rename, delete, empty diff and bad ref', () => {
  const dir = initRepo();
  try {
    assert.equal(detectFromGit(rules, 'main', dir).docs, false);
    assert.equal(detectFromGit(rules, 'missing-ref', dir).docs, false);
    assert.equal(detectFromGit(rules, '--help', dir).docs, false);

    write(dir, 'docs/guide.md', '# Guide updated\n');
    git(dir, ['add', '.']);
    git(dir, ['commit', '-m', 'docs']);
    assert.equal(detectFromGit(rules, 'main', dir).docs, true);

    git(dir, ['mv', 'crates/core/src/lib.rs', 'docs/lib.md']);
    git(dir, ['commit', '-m', 'rename code to docs']);
    assert.equal(detectFromGit(rules, 'main', dir).docs, false);

    git(dir, ['reset', '--hard', 'HEAD~1']);
    git(dir, ['rm', 'docs/guide.md']);
    git(dir, ['commit', '-m', 'delete doc']);
    assert.equal(detectFromGit(rules, 'main', dir).docs, false);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
