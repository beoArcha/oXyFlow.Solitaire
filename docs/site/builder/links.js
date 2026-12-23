'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { SITE, folderOf } = require('./languages.js');

/** Puts `values` in place of the names in braces, and fails at a name without a value. */
function fill(text, values) {
  return text.replace(/\{(\w+)\}/g, (mark, name) => {
    if (!(name in values)) {
      throw new Error(`a text of the site has ${mark}, which has no value`);
    }
    return values[name];
  });
}

/** The link to a written page; a page that a language does not have yet is the English one. */
function pageLink(language, page) {
  const source = path.join(SITE, 'src', folderOf(language.code), page.replace(/\.html$/, '.md'));
  return fs.existsSync(source) ? page : `../${page}`;
}

module.exports = { fill, pageLink };
