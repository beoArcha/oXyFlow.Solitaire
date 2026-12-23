'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { LANGUAGES, SITE, SOURCE_CODE, folderOf, hasText, textOf } = require('./languages.js');

const PICTURE = { file: 'klondike.svg', width: 1260, height: 760 };

function list(className, items) {
  return `<ul class="${className}">${items.map((item) => `<li>${item}</li>`).join('')}</ul>`;
}

/** A page that a language does not have yet is the English one. */
function pageLink(language, page) {
  const source = path.join(SITE, 'src', folderOf(language.code), page.replace(/\.html$/, '.md'));
  return fs.existsSync(source) ? page : `../${page}`;
}

function languageLink(language, current, up) {
  const mark = language.code === current ? ' aria-current="page"' : '';
  return `<a href="${up}${folderOf(language.code)}index.html" lang="${language.tag}" hreflang="${language.tag}"${mark}>${language.name}</a>`;
}

/** The offers to read the English start page in another language; the script of the site shows at most one. */
function suggestions() {
  const offers = LANGUAGES.filter(({ code }) => code !== SOURCE_CODE && hasText(code)).map(({ code, tag }) => {
    const { text, open, close } = textOf(code).suggestion;
    return `<p class="note suggestion" lang="${tag}" data-code="${code}" hidden>${text} <a href="${folderOf(code)}index.html" hreflang="${tag}">${open}</a> <button type="button">${close}</button></p>`;
  });
  return offers.join('\n');
}

/** The start page of a language as the Markdown of its book. */
function homePage(language, version) {
  const { home } = textOf(language.code);
  const up = language.code === SOURCE_CODE ? '' : '../';
  const picture = `${up}img/${language.pictures}/${PICTURE.file}`;
  return [
    ...(language.code === SOURCE_CODE ? [suggestions(), ''] : []),
    '<div class="home">',
    `<div class="hero"><h1>oXySol</h1><p class="tagline">${home.tagline}</p><p>${home.lead}</p>`,
    `<p class="cta"><a class="button" href="${pageLink(language, 'install.html')}" data-for="${home.button_for}">${home.button}</a><span>${home.under.replace('{version}', version)}</span></p></div>`,
    `<p class="shot"><img src="${picture}" width="${PICTURE.width}" height="${PICTURE.height}" alt="${home.picture}"></p>`,
    '',
    `## ${home.terminal_title}`,
    '',
    `<p>${home.terminal}</p>`,
    '',
    `## ${home.why_title}`,
    '',
    list('why', home.why.map(([title, text]) => `<strong>${title}</strong> ${text}`)),
    '',
    `## ${home.more_title}`,
    '',
    list('more', home.more.map(([target, title]) => `<a href="${pageLink(language, target)}">${title}</a>`)),
    '',
    `## ${home.languages_title}`,
    '',
    list('languages', LANGUAGES.map((other) => languageLink(other, language.code, up))),
    '</div>',
    '',
  ].join('\n');
}

module.exports = { homePage };
