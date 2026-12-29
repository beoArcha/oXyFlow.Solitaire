'use strict';

const assert = require('node:assert/strict');
const { test } = require('node:test');
const {
  brokenLinks,
  checkConflictMarkers,
  checkDecisionIds,
  isLinkChecked,
} = require('./check-docs.js');

function linkFindings(file, text, known) {
  const knownSet = new Set(known);
  return brokenLinks(file, text, (target) => knownSet.has(target));
}

test('good relative link passes', () => {
  const text = 'See [the workflow](tech/workflow.md) and ![pic](img/a.svg).';
  assert.deepEqual(linkFindings('docs/readme.md', text, ['docs/tech/workflow.md', 'docs/img/a.svg']), []);
});

test('broken relative link fails with its line', () => {
  const found = linkFindings('docs/readme.md', 'ok\nSee [gone](tech/missing.md).', []);
  assert.equal(found.length, 1);
  assert.equal(found[0].line, 2);
  assert.equal(found[0].severity, 'ERROR');
});

test('parent folders resolve against the file', () => {
  assert.deepEqual(linkFindings('docs/tech/x.md', '[up](../../AGENTS.md)', ['AGENTS.md']), []);
  assert.equal(linkFindings('docs/tech/x.md', '[up](../../AGENTS.md)', []).length, 1);
});

test('anchors are stripped and pure anchors ignored', () => {
  const text = '[a](#top) [b](tech/x.md#section)';
  assert.deepEqual(linkFindings('docs/r.md', text, ['docs/tech/x.md']), []);
  assert.equal(linkFindings('docs/r.md', text, []).length, 1);
});

test('external targets, code spans and fences are ignored', () => {
  const external = '[a](https://example.com/x) [b](mailto:a@b.c) [c](http://x.y)';
  assert.deepEqual(linkFindings('README.md', external, []), []);
  const code = '`[x](nope.md)`\n```\n[y](nope.md)\n```\n~~~\n[z](nope.md)\n~~~\n';
  assert.deepEqual(linkFindings('README.md', code, []), []);
});

test('titles, angle brackets and reference definitions are handled', () => {
  const text = '[a](a.md "title") [b](<b.md>)';
  assert.deepEqual(linkFindings('README.md', text, ['a.md', 'b.md']), []);
  assert.equal(linkFindings('README.md', '[ref]: missing.md', []).length, 1);
});

test('documents are checked and site pages are not', () => {
  assert.equal(isLinkChecked('README.md'), true);
  assert.equal(isLinkChecked('AGENTS.md'), true);
  assert.equal(isLinkChecked('docs/tech/workflow.md'), true);
  assert.equal(isLinkChecked('docs/site/src/en-US/questions.md'), false);
  assert.equal(isLinkChecked('docs/tech/picture.svg'), false);
});

test('conflict markers flag conflict blocks and ignore setext headings', () => {
  assert.deepEqual(checkConflictMarkers('docs/a.md', 'Title\n=======\n'), []);
  const bad = checkConflictMarkers('docs/a.md', '<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> other\n');
  assert.equal(bad.length, 3);
  assert.deepEqual(
    bad.map((item) => item.line),
    [1, 3, 5],
  );
});

test('decision IDs flag duplicate definitions as errors and unknown refs as warnings', () => {
  const files = [
    {
      file: 'docs/tech/decisions.md',
      text: '| R-01 | first |\n| R-01 | duplicate |\n### D-06 Heading\n',
    },
    {
      file: 'docs/tech/ui.md',
      text: 'See R-01, D-06, R-99 and R-01x and UTF-8.\n',
    },
    {
      file: 'AGENTS.md',
      text: 'See T-77.\n',
    },
  ];
  const found = checkDecisionIds(files);
  assert.deepEqual(
    found.map((item) => [item.severity, item.file, item.line]),
    [
      ['ERROR', 'docs/tech/decisions.md', 2],
      ['WARNING', 'docs/tech/ui.md', 1],
      ['WARNING', 'AGENTS.md', 1],
    ],
  );
});
