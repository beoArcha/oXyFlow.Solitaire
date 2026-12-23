'use strict';

const fs = require('node:fs');
const path = require('node:path');

const SITE = path.join(__dirname, '..');
const LANGUAGES = JSON.parse(fs.readFileSync(path.join(SITE, 'languages.json'), 'utf8'));
const SOURCE_CODE = 'en';

/** English lies in the root of the site, every other language in the folder of its code. */
function folderOf(code) {
  return code === SOURCE_CODE ? '' : `${code}/`;
}

/** The texts of a language. A language without a file yet shows the English ones. */
function textOf(code) {
  const file = path.join(SITE, 'text', `${code}.json`);
  return JSON.parse(fs.readFileSync(fs.existsSync(file) ? file : path.join(SITE, 'text', `${SOURCE_CODE}.json`), 'utf8'));
}

function hasText(code) {
  return fs.existsSync(path.join(SITE, 'text', `${code}.json`));
}

module.exports = { LANGUAGES, SITE, SOURCE_CODE, folderOf, hasText, textOf };
