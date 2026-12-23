'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { LANGUAGES, SOURCE_CODE, folderOf, textOf } = require('./languages.js');

const SITE_URL = 'https://beoarcha.github.io/oXyFlow.Solitaire/';
const START_PAGE = 'index.html';
const NOT_FOUND_PAGE = '404.html';
const FRAME_PAGE = 'toc.html';

/** Every page of the book in `folder`, without the folders of the other languages. */
function pagesIn(folder, prefix = '') {
  const others = new Set(LANGUAGES.map((language) => language.code));
  return fs.readdirSync(path.join(folder, prefix), { withFileTypes: true }).flatMap((entry) => {
    if (entry.isDirectory()) {
      return prefix === '' && others.has(entry.name) ? [] : pagesIn(folder, `${prefix}${entry.name}/`);
    }
    return entry.name.endsWith('.html') && entry.name !== FRAME_PAGE ? [prefix + entry.name] : [];
  });
}

function twinOf(out, code, page) {
  const twin = folderOf(code) + page;
  return page !== NOT_FOUND_PAGE && fs.existsSync(path.join(out, twin)) ? twin : folderOf(code) + START_PAGE;
}

function languageMenu(out, language, page, label) {
  const up = '../'.repeat((folderOf(language.code) + page).split('/').length - 1);
  const links = LANGUAGES.map(({ code, tag, name }) => {
    const mark = code === language.code ? ' aria-current="page"' : '';
    return `<li><a href="${up}${twinOf(out, code, page)}" lang="${tag}" hreflang="${tag}"${mark}>${name}</a></li>`;
  });
  return `<details class="language-menu"><summary><span class="spoken">${label}: </span>${language.name}</summary><ul>${links.join('')}</ul></details>`;
}

/** The page for a missing address has no twins: only the root of the site has one. */
function alternates(out, page) {
  if (page === NOT_FOUND_PAGE) {
    return '';
  }
  return LANGUAGES.filter(({ code }) => fs.existsSync(path.join(out, folderOf(code), page)))
    .map(({ code, tag }) => `<link rel="alternate" hreflang="${tag}" href="${SITE_URL}${folderOf(code)}${page.replace(/^index\.html$/, '')}">`)
    .join('');
}

/** Replaces text that mdBook writes, and fails when another version of mdBook writes it differently. */
function replace(html, find, put, page) {
  if (!html.includes(find)) {
    throw new Error(`${page}: mdBook did not write ${find}; build with the version pinned in .github/actions/setup-mdbook`);
  }
  return html.replaceAll(find, () => put);
}

/** The keys that work on every page, in place of the English window that `?` opens in mdBook. */
function keysWindow({ menu, suggestion }) {
  const rows = [
    ['<kbd>←</kbd> <kbd>→</kbd>', menu.pages],
    ['<kbd>S</kbd> <kbd>/</kbd>', menu.search],
    ['<kbd>Esc</kbd>', suggestion.close],
  ];
  return `<div id="mdbook-help-popup">${rows.map(([keys, use]) => `<p>${keys} ${use}</p>`).join('')}</div>`;
}

function withKeysWindow(html, text, page) {
  const window = /<div id="mdbook-help-popup">[^]*?<\/div>\s*<\/div>/;
  const [found] = html.match(window) ?? ['<div id="mdbook-help-popup">'];
  return replace(html, found, keysWindow(text), page);
}

function replacements(text, menu) {
  return [
    ['<main>', '<main id="main-text" tabindex="-1">'],
    ['<div class="right-buttons">', `<div class="right-buttons">${menu}`],
    ['<h1 class="menu-title">oXySol</h1>', '<div class="menu-title">oXySol</div>'],
    ['<label id="sidebar-toggle"', '<label id="sidebar-toggle" tabindex="0" role="button"'],
    ['<iframe class="sidebar-iframe-outer"', `<iframe title="${text.contents}" class="sidebar-iframe-outer"`],
    ['<input type="search"', `<input type="search" aria-label="${text.search}"`],
    ['placeholder="Search this book ..."', `placeholder="${text.search}"`],
    ['id="searchresults-header"', 'id="searchresults-header" role="status"'],
    ['"Table of contents"', `"${text.contents}"`],
    ['"Page navigation"', `"${text.pages}"`],
    ['Toggle Table of Contents', text.toggle],
    ['Change theme', text.theme],
    ['aria-label="Themes"', `aria-label="${text.theme}"`],
    ['Search (`/`)', text.search],
    ['Toggle Searchbar', text.search],
    ['Git repository', text.code],
  ];
}

function withLazyPictures(html) {
  let pictures = 0;
  return html.replace(/<img /g, (tag) => {
    pictures += 1;
    return pictures === 1 ? tag : '<img loading="lazy" ';
  });
}

/** One page of mdBook in the language of its book, with the language menu and the links to its twins. */
function finishPage(html, out, language, page) {
  const text = textOf(language.code);
  const menu = languageMenu(out, language, page, text.menu.language);
  const translated = replacements(text.menu, menu).reduce((done, [find, put]) => replace(done, find, put, page), html);
  const finished = withKeysWindow(translated, text, page)
    .replace(/<body[^>]*>/, (tag) => `${tag}<a class="skip" href="#main-text">${text.menu.skip}</a>`)
    .replace(/<meta name="description"[^>]*>/, () => `<meta name="description" content="${text.description}">${alternates(out, page)}`)
    .replaceAll('Previous chapter', () => text.menu.previous)
    .replaceAll('Next chapter', () => text.menu.next)
    .replaceAll('<a class="header"', '<a class="header" tabindex="-1"');
  const titled = page === START_PAGE ? finished.replace(/<title>[^<]*<\/title>/, () => `<title>oXySol: ${text.home.tagline}</title>`) : finished;
  return withLazyPictures(titled);
}

/** GitHub Pages serves only the page for a missing address in the root of the site. */
function dropUnusedNotFoundPage(folder, language) {
  if (language.code !== SOURCE_CODE) {
    fs.rmSync(path.join(folder, NOT_FOUND_PAGE));
  }
}

function finishBook(out, language) {
  const folder = path.join(out, folderOf(language.code));
  dropUnusedNotFoundPage(folder, language);
  for (const page of pagesIn(folder)) {
    const file = path.join(folder, page);
    fs.writeFileSync(file, finishPage(fs.readFileSync(file, 'utf8'), out, language, page));
  }
}

/** The English introduction had an address of its own before the start page took its place. */
function writeOldAddress(out) {
  fs.mkdirSync(path.join(out, SOURCE_CODE), { recursive: true });
  fs.writeFileSync(
    path.join(out, SOURCE_CODE, START_PAGE),
    '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>oXySol</title><meta http-equiv="refresh" content="0; url=../index.html"><link rel="canonical" href="' +
      SITE_URL +
      '"></head><body><a href="../index.html">oXySol</a></body></html>\n',
  );
}

module.exports = { finishBook, writeOldAddress };
