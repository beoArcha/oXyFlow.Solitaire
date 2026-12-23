'use strict';

const { LANGUAGES, SOURCE_CODE } = require('./languages.js');

const ENTRY = /^(\s*- \[.*\]\()([^)]+)(\)\s*)$/;

function languageOf(target) {
  const folder = target.split('/')[0];
  return LANGUAGES.some((language) => language.code === folder) ? folder : SOURCE_CODE;
}

/** The chapters of one language, with targets relative to its own folder. */
function entriesOf(summary, code) {
  return summary
    .split(/\r?\n/)
    .map((line) => line.match(ENTRY))
    .filter((match) => match && languageOf(match[2]) === code)
    .map(([, before, target, after]) => before + (code === SOURCE_CODE ? target : target.slice(code.length + 1)) + after);
}

/** The `SUMMARY.md` of the book of one language; `menu` names the pages that the build makes. */
function summaryOf(summary, code, menu) {
  const made = [`[${menu.home}](index.md)`, '', `- [${menu.download}](install.md)`];
  return ['# Summary', '', ...made, ...entriesOf(summary, code), ''].join('\n');
}

module.exports = { entriesOf, summaryOf };
