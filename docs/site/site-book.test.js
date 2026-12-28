'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');
const { LANGUAGES, SITE, SOURCE_CODE, folderOf, textOf } = require('./builder/languages.js');
const { SYSTEMS, assetOf, versionOf } = require('./builder/release.js');
const { GOOGLE_SITE_VERIFICATION, NOT_FOUND_PAGE, PREVIEW, START_PAGE, readMetadata } = require('./builder/search.js');

const BOOK = path.resolve(process.env.SITE_BOOK || path.join(SITE, 'book'));
const RELEASE = JSON.parse(fs.readFileSync(process.env.SITE_RELEASE || path.join(SITE, 'sample-release.json'), 'utf8'));
const METADATA = readMetadata();
const SITE_URL = 'https://beoarcha.github.io/oXyFlow.Solitaire/';
const PAGES = [
  'accessibility.html', 'build.html', 'controls.html', 'features.html', 'gallery.html', 'index.html', 'install.html',
  'looks.html', 'questions.html', 'rules.html', 'rules/belle_lucie.html', 'rules/canfield.html', 'rules/free_cell.html',
  'rules/golf.html', 'rules/klondike.html', 'rules/monte_carlo.html', 'rules/pyramid.html', 'rules/scorpion.html',
  'rules/spider.html', 'rules/tri_peaks.html', 'rules/yukon.html',
];
const CACHE = new Map();
function readFile(file) {
  if (!CACHE.has(file)) {
    CACHE.set(file, fs.readFileSync(file, 'utf8'));
  }
  return CACHE.get(file);
}
function pageFile(language, page) {
  return path.join(BOOK, folderOf(language.code), page);
}
function readPage(language, page) {
  return readFile(pageFile(language, page));
}
function decodeHtml(value) {
  return value
    .replace(/&#x([0-9a-f]+);/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, number) => String.fromCodePoint(Number.parseInt(number, 10)))
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}
function entities(kind, html) {
  const result = [];
  const pattern = new RegExp(`<${kind}\\s+([^>]+)>`, 'g');
  for (const match of html.matchAll(pattern)) {
    const attributes = {};
    for (const attribute of match[1].matchAll(/([a-z:-]+)="([^"]*)"/g)) {
      attributes[attribute[1]] = decodeHtml(attribute[2]);
    }
    result.push(attributes);
  }
  return result;
}
function links(html) { return entities('link', html); }
function metas(html) { return entities('meta', html); }
function metaContent(html, attribute, value) {
  return metas(html)
    .filter((meta) => meta[attribute] === value)
    .map((meta) => meta.content);
}
function canonicalFor(language, page) {
  return `${SITE_URL}${folderOf(language.code)}${page === START_PAGE ? '' : page}`;
}
function urlToFile(url) {
  assert.ok(url.startsWith(SITE_URL), `not on the site: ${url}`);
  const relative = url.slice(SITE_URL.length);
  const target = relative === '' || relative.endsWith('/') ? `${relative}index.html` : relative;
  const file = path.join(BOOK, target.split('/').join(path.sep));
  assert.ok(fs.existsSync(file), `address does not exist: ${url}`);
  return file;
}
function jsonLdOf(html) {
  return [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((match) => match[1]);
}
function allHtmlFiles(directory, found = []) {
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const child = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      allHtmlFiles(child, found);
    } else if (entry.name.endsWith('.html')) {
      found.push(child);
    }
  }
  return found;
}
test('every page in every language has one canonical address that exists', () => {
  for (const language of LANGUAGES) {
    for (const page of PAGES) {
      const html = readPage(language, page);
      const canonical = links(html).filter((link) => link.rel === 'canonical');
      assert.equal(canonical.length, 1, `${language.code}: ${page}`);
      assert.equal(canonical[0].href, canonicalFor(language, page), `${language.code}: ${page}`);
      urlToFile(canonical[0].href);
    }
  }
  const notFound = readFile(path.join(BOOK, NOT_FOUND_PAGE));
  assert.equal(links(notFound).filter((link) => link.rel === 'canonical').length, 0);
  assert.equal(links(notFound).filter((link) => link.rel === 'alternate').length, 0);
  assert.ok(metaContent(notFound, 'name', 'robots').includes('noindex'));
});
test('the hreflang links are mutual and the English page is the default', () => {
  for (const language of LANGUAGES) {
    for (const page of PAGES) {
      const alternates = links(readPage(language, page)).filter((link) => link.rel === 'alternate');
      assert.deepEqual(
        alternates.map((link) => link.hreflang).sort(),
        [...LANGUAGES.map((one) => one.tag), 'x-default'].sort(),
        `${language.code}: ${page}`,
      );
      for (const twin of LANGUAGES) {
        const link = alternates.find((one) => one.hreflang === twin.tag);
        assert.equal(link.href, canonicalFor(twin, page), `${language.code}: ${page} -> ${twin.code}`);
        urlToFile(link.href);
        const back = links(readPage(twin, page)).filter((one) => one.rel === 'alternate');
        assert.equal(back.find((one) => one.hreflang === language.tag).href, canonicalFor(language, page));
      }
      const fallback = alternates.find((one) => one.hreflang === 'x-default');
      const english = LANGUAGES.find((one) => one.code === SOURCE_CODE);
      assert.equal(fallback.href, canonicalFor(english, page), `${language.code}: ${page} x-default`);
    }
  }
});
test('the sitemap lists exactly the pages that may be found and their twins', () => {
  const sitemap = readFile(path.join(BOOK, 'sitemap.xml'));
  assert.ok(sitemap.startsWith('<?xml version="1.0" encoding="UTF-8"?>'));
  assert.ok(
    sitemap.includes('<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">'),
  );
  const entries = [...sitemap.matchAll(/<url>([\s\S]*?)<\/url>/g)].map((match) => match[1]);
  const targets = new Map(
    LANGUAGES.flatMap((language) => PAGES.map((page) => [canonicalFor(language, page), { language, page }])),
  );
  const wanted = new Set(targets.keys());
  const found = new Set();
  for (const entry of entries) {
    const [, loc] = entry.match(/<loc>([^<]+)<\/loc>/);
    assert.ok(!found.has(loc), `twice in sitemap: ${loc}`);
    found.add(loc);
    urlToFile(loc);
    const target = targets.get(loc);
    assert.ok(target, `unexpected sitemap address ${loc}`);
    const alternates = [...entry.matchAll(/<xhtml:link rel="alternate" hreflang="([^"]+)" href="([^"]+)"\/>/g)];
    assert.equal(alternates.length, LANGUAGES.length + 1, loc);
    for (const twin of LANGUAGES) {
      const link = alternates.find((one) => one[1] === twin.tag);
      assert.equal(link[2], canonicalFor(twin, target.page), loc);
    }
    const fallback = alternates.find((one) => one[1] === 'x-default');
    assert.equal(
      fallback[2],
      canonicalFor(LANGUAGES.find((one) => one.code === SOURCE_CODE), target.page),
      loc,
    );
  }
  assert.deepEqual([...found].sort(), [...wanted].sort());
  assert.equal(found.size, 336);
  assert.ok(!found.has(`${SITE_URL}${NOT_FOUND_PAGE}`));
  assert.ok(!found.has(`${SITE_URL}${SOURCE_CODE}/index.html`));
  assert.ok(fs.existsSync(path.join(BOOK, SOURCE_CODE, START_PAGE)));
});
test('no two pages of a language share a description and the start page keeps its own', () => {
  for (const language of LANGUAGES) {
    const descriptions = PAGES.map((page) => {
      const found = metaContent(readPage(language, page), 'name', 'description');
      assert.equal(found.length, 1, `${language.code}: ${page}`);
      assert.ok(found[0].length > 0, `${language.code}: ${page}`);
      return found[0];
    });
    if (language.code === SOURCE_CODE) {
      const notFound = metaContent(readFile(path.join(BOOK, NOT_FOUND_PAGE)), 'name', 'description');
      assert.equal(notFound.length, 1);
      descriptions.push(notFound[0]);
    }
    assert.equal(new Set(descriptions).size, descriptions.length, language.code);
    assert.equal(metaContent(readPage(language, START_PAGE), 'name', 'description')[0], textOf(language.code).description);
  }
});
test('the JSON-LD parses, describes the release, and has no invented rating or review', () => {
  const version = versionOf(RELEASE);
  const downloadUrl = assetOf(RELEASE, SYSTEMS.windows.install[0]).url;
  for (const language of LANGUAGES) {
    for (const page of PAGES) {
      const html = readPage(language, page);
      const scripts = jsonLdOf(html);
      assert.equal(scripts.length, 1, `${language.code}: ${page}`);
      assert.ok(!scripts[0].includes('<'), `${language.code}: ${page} has an unescaped <`);
      const data = JSON.parse(scripts[0]);
      assert.equal(data['@context'], 'https://schema.org');
      assert.ok(!('aggregateRating' in data), `${language.code}: ${page}`);
      assert.ok(!('review' in data), `${language.code}: ${page}`);
      if (page === START_PAGE || page === 'install.html') {
        assert.deepEqual(data['@type'], ['SoftwareApplication', 'VideoGame']);
        assert.equal(data.name, METADATA.product);
        assert.equal(data.description, metaContent(html, 'name', 'description')[0]);
        assert.equal(data.image, `${SITE_URL}${PREVIEW.file}`);
        assert.equal(data.applicationCategory, 'GameApplication');
        assert.equal(data.softwareVersion, version);
        assert.equal(data.downloadUrl, downloadUrl);
        assert.equal(data.offers.price, 0);
        assert.equal(data.inLanguage, language.tag);
        assert.equal(data.license, METADATA.license_url);
        assert.equal(data.license, `${METADATA.repository_url}/blob/main/LICENSE`);
        assert.ok(fs.existsSync(path.join(SITE, '..', '..', 'LICENSE')));
        assert.equal(data.sameAs, METADATA.repository_url);
        assert.ok(!('codeRepository' in data));
        for (const id of Object.keys(SYSTEMS)) {
          assert.ok(data.operatingSystem.includes(textOf(language.code).download[id].name), `${language.code}: ${id}`);
        }
      } else {
        assert.equal(data['@type'], 'BreadcrumbList');
        assert.ok(Array.isArray(data.itemListElement) && data.itemListElement.length >= 2);
        data.itemListElement.forEach((item, index) => assert.equal(item.position, index + 1));
        assert.equal(data.itemListElement[0].item, canonicalFor(language, START_PAGE));
        assert.equal(data.itemListElement[data.itemListElement.length - 1].item, canonicalFor(language, page));
      }
    }
  }
  const notFound = readFile(path.join(BOOK, NOT_FOUND_PAGE));
  assert.equal(jsonLdOf(notFound).length, 0);
});
test('every page has link preview tags with the picture', () => {
  for (const language of LANGUAGES) {
    for (const page of PAGES) {
      const html = readPage(language, page);
      const metadata = metas(html);
      const values = (attribute, name) => metadata.filter((meta) => meta[attribute] === name).map((meta) => meta.content);
      for (const property of ['og:title', 'og:description', 'og:url', 'og:type', 'og:locale', 'og:site_name']) {
        assert.equal(values('property', property).length, 1, `${language.code}: ${page} ${property}`);
        assert.ok(values('property', property)[0].length > 0, `${language.code}: ${page} ${property}`);
      }
      for (const name of ['twitter:card', 'twitter:title', 'twitter:description']) {
        assert.equal(values('name', name).length, 1, `${language.code}: ${page} ${name}`);
        assert.ok(values('name', name)[0].length > 0, `${language.code}: ${page} ${name}`);
      }
      assert.equal(values('property', 'og:description')[0], metaContent(html, 'name', 'description')[0]);
      assert.equal(values('property', 'og:url')[0], canonicalFor(language, page));
      assert.equal(values('property', 'og:locale')[0], language.locale);
      assert.match(language.locale, /^[a-z]{2}_[A-Z]{2}$/);
      assert.equal(values('property', 'og:site_name')[0], METADATA.product);
      assert.deepEqual(values('name', 'twitter:card'), ['summary_large_image']);
      const alt = textOf(language.code).home.picture;
      const picture = `${SITE_URL}${PREVIEW.file}`;
      urlToFile(picture);
      const wanted = { '': picture, ':type': PREVIEW.type, ':width': String(PREVIEW.width), ':height': String(PREVIEW.height), ':alt': alt };
      for (const [part, content] of Object.entries(wanted)) {
        assert.deepEqual(values('property', `og:image${part}`), [content], `${language.code}: ${page} og:image${part}`);
      }
      assert.deepEqual(values('name', 'twitter:image'), [picture]);
      assert.deepEqual(values('name', 'twitter:image:alt'), [alt]);
    }
  }
  const notFound = metas(readFile(path.join(BOOK, NOT_FOUND_PAGE)));
  assert.equal(notFound.filter((meta) => meta.property === 'og:url').length, 0);
  assert.ok(!notFound.some((meta) => /^(og|twitter):image(:|$)/.test(meta.property || meta.name || '')));
});
test('every page shows the icon of the game and not the one of mdBook', () => {
  const icons = path.join(SITE, '..', '..', 'assets', 'icon');
  const sources = { '.svg': path.join(icons, 'oxysol-32.svg'), '.png': path.join(icons, 'generated', 'oxysol-256.png') };
  for (const language of LANGUAGES) {
    for (const page of PAGES) {
      const file = pageFile(language, page);
      const found = links(readPage(language, page)).filter(({ rel }) => rel === 'icon' || rel === 'shortcut icon');
      assert.equal(found.length, 2, `${language.code}/${page}`);
      for (const { href } of found) {
        const icon = fs.readFileSync(path.resolve(path.dirname(file), href));
        assert.ok(icon.equals(fs.readFileSync(sources[path.extname(href)])), `${language.code}/${page}: ${href}`);
      }
    }
  }
});

test('the Google verification tag is on the English start page only', () => {
  const english = LANGUAGES.find((one) => one.code === SOURCE_CODE);
  const start = readPage(english, START_PAGE);
  const tag = `<meta name="google-site-verification" content="${GOOGLE_SITE_VERIFICATION}">`;
  assert.ok(start.includes(tag));
  assert.equal(start.split('google-site-verification').length - 1, 1);
  for (const file of allHtmlFiles(BOOK)) {
    if (file === pageFile(english, START_PAGE)) {
      continue;
    }
    const text = readFile(file);
    assert.equal(text.split('google-site-verification').length - 1, 0, path.relative(BOOK, file));
  }
});
test('rules pages name the game and never use the controls section; controls and questions use headings', () => {
  for (const language of LANGUAGES) {
    for (const page of PAGES.filter((one) => one.startsWith('rules/'))) {
      const html = readPage(language, page);
      const main = html.match(/<main[^>]*>([\s\S]*?)<\/main>/)[1];
      const heading = decodeHtml(main.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)[1].replace(/<[^>]*>/g, '')).trim();
      const description = metaContent(html, 'name', 'description')[0];
      assert.ok(description.startsWith(`${heading}: `), `${language.code}: ${page}`);
      const controls = main.split(/<h2[^>]*>/i).find((section) => section.includes('<kbd>'));
      if (controls) {
        const paragraphs = [...controls.matchAll(/<p[^>]*>([\s\S]*?)<\/p>/gi)].map((match) =>
          decodeHtml(match[1].replace(/<[^>]*>/g, '')).replace(/\s+/g, ' ').trim(),
        );
        assert.ok(!paragraphs.includes(description), `${language.code}: ${page} uses controls text`);
      }
    }
    for (const page of ['controls.html', 'questions.html']) {
      const html = readPage(language, page);
      const main = html.match(/<main[^>]*>([\s\S]*?)<\/main>/)[1];
      const heading = decodeHtml(main.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)[1].replace(/<[^>]*>/g, '')).trim();
      const description = metaContent(html, 'name', 'description')[0];
      assert.ok(description.startsWith(`${heading}: `), `${language.code}: ${page}`);
      assert.ok(!description.includes(' — '), `${language.code}: ${page}`);
    }
  }
});
test('pages link to the start page by folder instead of index.html', () => {
  for (const file of allHtmlFiles(BOOK)) {
    const relative = path.relative(BOOK, file).split(path.sep).join('/');
    const text = readFile(file);
    for (const match of text.matchAll(/href="([^"]*index\.html[^"]*)"/g)) {
      if (/^[a-z][a-z0-9+.-]*:/i.test(match[1]) || match[1].startsWith('//')) {
        continue;
      }
      assert.fail(`${relative} links to ${match[1]}`);
    }
  }
});
