'use strict';

const { textOf } = require('./languages.js');
const { fill, pageLink } = require('./links.js');
const { CHECKSUMS, RELEASES_URL, SYSTEMS, assetOf, versionOf } = require('./release.js');

const BYTES_IN_MEGABYTE = 1e6;
const BUILD_PAGE = 'build.html';

function sizeOf(asset, tag) {
  const size = new Intl.NumberFormat(tag, { maximumFractionDigits: 1 }).format(asset.size / BYTES_IN_MEGABYTE);
  return `${size} MB`;
}

function buttons(page, endings, labels, main) {
  const links = endings.map((ending, index) => {
    const asset = assetOf(page.release, ending);
    const look = index < main ? 'button' : 'button second';
    return `<a class="${look}" href="${asset.url}">${labels[index]} <small>${sizeOf(asset, page.language.tag)}</small></a>`;
  });
  return `<p class="files">${links.join('')}</p>`;
}

function steps(items) {
  return `<ol>${items.map((item) => `<li>${item}</li>`).join('')}</ol>`;
}

function details(title, body) {
  return `<details><summary>${title}</summary>${body}</details>`;
}

function systemSection(page, id) {
  const { text, values } = page;
  const own = text[id];
  const files = SYSTEMS[id];
  return [
    `<section class="system" id="${id}" data-yours="${text.yours}">`,
    '',
    `## ${own.name} {#${id}-title}`,
    '',
    `<p class="for">${own.for}</p>`,
    '<div class="ways">',
    `<div class="way"><h3>${text.install}</h3><p class="best">${text.install_best}</p><p>${own.install_text}</p>${buttons(page, files.install, own.files_install, files.main)}</div>`,
    `<div class="way"><h3>${text.portable}</h3><p>${own.portable_text}</p>${buttons(page, files.portable, own.files_portable, 0)}</div>`,
    '</div>',
    `<p>${fill(own.which, values)}</p>`,
    `<h3>${text.steps_install}</h3>`,
    fill(steps(own.steps), values),
    details(text.steps_portable, steps(own.steps_portable)),
    details(text.update, `<p>${own.update}</p>`),
    details(text.remove, `<p>${own.remove}</p>`),
    '',
    '</section>',
    '',
  ].join('\n');
}

/** A name that a shell completes with the processor, so that one command fits the normal and the ARM file. */
function anyProcessor(name) {
  return name.replace(/(amd64|x86_64)(?=\.\w+$)/, '*');
}

/** The download page of a language as the Markdown of its book. */
function downloadPage(language, release) {
  const text = textOf(language.code).download;
  const values = {
    version: versionOf(release),
    deb: anyProcessor(assetOf(release, SYSTEMS.linux.install[0]).name),
    rpm: anyProcessor(assetOf(release, SYSTEMS.linux.install[1]).name),
    sums: assetOf(release, CHECKSUMS).url,
    releases: RELEASES_URL,
    build: pageLink(language, BUILD_PAGE),
  };
  const page = { language, release, text, values };
  const ids = Object.keys(SYSTEMS);
  return [
    `# ${text.title}`,
    '',
    `<p>${fill(text.lead, values)}</p>`,
    `<p class="note" id="phone" hidden>${text.phone}</p>`,
    `<p class="jump">${text.jump} ${ids.map((id) => `<a href="#${id}">${text[id].name}</a>`).join(' ')}</p>`,
    '<div>',
    ids.map((id) => systemSection(page, id)).join('\n'),
    '</div>',
    '',
    `## ${text.other_title} {#good-to-know}`,
    '',
    `<ul>${text.other.map((item) => `<li>${fill(item, values)}</li>`).join('')}</ul>`,
    '',
  ].join('\n');
}

module.exports = { downloadPage };
