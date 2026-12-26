'use strict';

const { LANGUAGES, SOURCE_CODE, folderOf, hasText, textOf } = require('./languages.js');
const { fill, pageLink } = require('./links.js');

const ISSUES_URL = 'https://github.com/beoArcha/oXyFlow.Solitaire/issues';
const PICTURE = { file: 'klondike.svg', width: 1260, height: 760 };

function list(className, items) {
  return `<ul class="${className}">${items.map((item) => `<li>${item}</li>`).join('')}</ul>`;
}

function languageLink(language, current, up) {
  const mark = language.code === current ? ' aria-current="page"' : '';
  const href = `${up}${folderOf(language.code)}` || './';
  return `<a href="${href}" lang="${language.tag}" hreflang="${language.tag}"${mark}>${language.name}</a>`;
}

/** The offers to read the English start page in another language; the script of the site shows at most one. */
function suggestions() {
  const offers = LANGUAGES.filter(({ code }) => code !== SOURCE_CODE && hasText(code)).map(({ code, tag }) => {
    const { text, open, close } = textOf(code).suggestion;
    return `<p class="note suggestion" lang="${tag}" data-code="${code}" hidden>${text} <a href="${folderOf(code)}" hreflang="${tag}">${open}</a> <button type="button">${close}</button></p>`;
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
    `<p class="cta"><a class="button" href="install.html" data-for="${home.button_for}">${home.button}</a><span>${fill(home.under, { version })}</span></p></div>`,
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
    `<p>${fill(home.mistake, { issues: ISSUES_URL })}</p>`,
    '</div>',
    '',
  ].join('\n');
}

module.exports = { homePage };
