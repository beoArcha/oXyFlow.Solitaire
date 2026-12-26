'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { LANGUAGES, SITE, SOURCE_CODE, folderOf, textOf } = require('./languages.js');
const { plainText } = require('./descriptions.js');
const { SYSTEMS, assetOf, versionOf } = require('./release.js');

const START_PAGE = 'index.html';
const INSTALL_PAGE = 'install.html';
const NOT_FOUND_PAGE = '404.html';
/** The picture of a shared link, drawn by `cargo xtask-art screenshots`; every language shows the same one. */
const PREVIEW = { file: 'img/preview.png', type: 'image/png', width: 1200, height: 630 };
const FREE_PRICE = 0;
const PRICE_CURRENCY = 'USD';
// Public proof of ownership; keep it while Search Console uses the property.
const GOOGLE_SITE_VERIFICATION = 'CzvArY8NAbpS91whOGkyyBtbGNDo6Tw_oBtzDWA7hCU';

function escapeHtml(value) {
  return String(value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function canonicalUrl(siteUrl, code, page) {
  return `${siteUrl}${folderOf(code)}${page === START_PAGE ? '' : page}`;
}

function pageTitle(html) {
  const match = html.match(/<title>([\s\S]*?)<\/title>/i);
  return match ? plainText(match[1]) : '';
}

function headingOf(html) {
  const match = html.match(/<h1[^>]*>([\s\S]*?)<\/h1>/i);
  return match ? plainText(match[1]) : pageTitle(html);
}

function alternateTags(out, siteUrl, page) {
  if (page === NOT_FOUND_PAGE) {
    return [];
  }
  const tags = LANGUAGES.filter(({ code }) => fs.existsSync(path.join(out, folderOf(code), page))).map(
    ({ code, tag }) => `<link rel="alternate" hreflang="${tag}" href="${escapeHtml(canonicalUrl(siteUrl, code, page))}">`,
  );
  if (fs.existsSync(path.join(out, folderOf(SOURCE_CODE), page))) {
    tags.push(`<link rel="alternate" hreflang="x-default" href="${escapeHtml(canonicalUrl(siteUrl, SOURCE_CODE, page))}">`);
  }
  return tags;
}

function previewTags(siteUrl, language) {
  const address = escapeHtml(`${siteUrl}${PREVIEW.file}`);
  const alt = escapeHtml(textOf(language.code).home.picture);
  return [
    `<meta property="og:image" content="${address}">`,
    `<meta property="og:image:type" content="${PREVIEW.type}">`,
    `<meta property="og:image:width" content="${PREVIEW.width}">`,
    `<meta property="og:image:height" content="${PREVIEW.height}">`,
    `<meta property="og:image:alt" content="${alt}">`,
    `<meta name="twitter:image" content="${address}">`,
    `<meta name="twitter:image:alt" content="${alt}">`,
  ];
}

function applicationData({ siteUrl, language, description, metadata, release }) {
  const { download } = textOf(language.code);
  return {
    '@context': 'https://schema.org',
    '@type': ['SoftwareApplication', 'VideoGame'],
    name: metadata.product,
    description,
    image: `${siteUrl}${PREVIEW.file}`,
    applicationCategory: 'GameApplication',
    operatingSystem: Object.keys(SYSTEMS).map((id) => download[id].name).join(', '),
    softwareVersion: versionOf(release),
    downloadUrl: assetOf(release, SYSTEMS.windows.install[0]).url,
    offers: { '@type': 'Offer', price: FREE_PRICE, priceCurrency: PRICE_CURRENCY },
    inLanguage: language.tag,
    license: metadata.license_url,
    sameAs: metadata.repository_url,
  };
}

function breadcrumbData({ html, out, siteUrl, language, page }) {
  const text = textOf(language.code);
  const items = [{ '@type': 'ListItem', position: 1, name: text.menu.home, item: canonicalUrl(siteUrl, language.code, START_PAGE) }];
  if (page.startsWith('rules/')) {
    const parentFile = path.join(out, folderOf(language.code), 'rules.html');
    if (fs.existsSync(parentFile)) {
      items.push({
        '@type': 'ListItem',
        position: items.length + 1,
        name: headingOf(fs.readFileSync(parentFile, 'utf8')),
        item: canonicalUrl(siteUrl, language.code, 'rules.html'),
      });
    }
  }
  items.push({ '@type': 'ListItem', position: items.length + 1, name: headingOf(html), item: canonicalUrl(siteUrl, language.code, page) });
  return { '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: items };
}

function jsonLdScript(data) {
  return `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;
}

function headTags({ html, out, siteUrl, language, page, description, metadata, release }) {
  const title = pageTitle(html);
  const canonical = page === NOT_FOUND_PAGE ? null : canonicalUrl(siteUrl, language.code, page);
  const tags = [`<meta name="description" content="${escapeHtml(description)}">`];
  if (page === NOT_FOUND_PAGE) {
    tags.push('<meta name="robots" content="noindex">');
  }
  if (language.code === SOURCE_CODE && page === START_PAGE) {
    tags.push(`<meta name="google-site-verification" content="${GOOGLE_SITE_VERIFICATION}">`);
  }
  if (canonical) {
    tags.push(`<link rel="canonical" href="${escapeHtml(canonical)}">`);
    tags.push(...alternateTags(out, siteUrl, page));
  }
  tags.push(
    `<meta property="og:title" content="${escapeHtml(title)}">`,
    `<meta property="og:description" content="${escapeHtml(description)}">`,
    ...(canonical ? [`<meta property="og:url" content="${escapeHtml(canonical)}">`] : []),
    '<meta property="og:type" content="website">',
    `<meta property="og:locale" content="${language.locale}">`,
    `<meta property="og:site_name" content="${escapeHtml(metadata.product)}">`,
    `<meta name="twitter:card" content="${page === NOT_FOUND_PAGE ? 'summary' : 'summary_large_image'}">`,
    `<meta name="twitter:title" content="${escapeHtml(title)}">`,
    `<meta name="twitter:description" content="${escapeHtml(description)}">`,
    ...(page === NOT_FOUND_PAGE ? [] : previewTags(siteUrl, language)),
  );
  if (page !== NOT_FOUND_PAGE) {
    const context = { html, out, siteUrl, language, page, description, metadata, release };
    tags.push(jsonLdScript(page === START_PAGE || page === INSTALL_PAGE ? applicationData(context) : breadcrumbData(context)));
  }
  return tags.join('\n        ');
}

function rewriteIndexLinks(html) {
  return html.replace(/href="([^"]+)"/g, (whole, href) => {
    if (/^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith('//') || href.startsWith('#')) {
      return whole;
    }
    const suffixAt = href.search(/[?#]/);
    const pathPart = suffixAt === -1 ? href : href.slice(0, suffixAt);
    const suffix = suffixAt === -1 ? '' : href.slice(suffixAt);
    if (!pathPart.endsWith(START_PAGE)) {
      return whole;
    }
    const before = pathPart.slice(0, -START_PAGE.length);
    return `href="${before === '' ? './' : before}${suffix}"`;
  });
}

function readMetadata() {
  const root = path.join(SITE, '..', '..');
  if (!fs.existsSync(path.join(root, 'LICENSE'))) {
    throw new Error('LICENSE file is missing');
  }
  const text = fs.readFileSync(path.join(root, 'metadata.toml'), 'utf8');
  const valueOf = (key) => {
    const match = text.match(new RegExp(`^\\s*${key}\\s*=\\s*"([^"]*)"`, 'm'));
    if (!match) {
      throw new Error(`metadata.toml has no ${key}`);
    }
    return match[1];
  };
  const repositoryUrl = valueOf('repository_url').replace(/\/$/, '');
  return {
    product: valueOf('product'),
    license: valueOf('license'),
    repository_url: repositoryUrl,
    license_url: `${repositoryUrl}/blob/main/LICENSE`,
  };
}

function writeSitemap(out, siteUrl, entries) {
  const pages = [...new Set(entries.flatMap((entry) => entry.pages))].sort((left, right) => {
    if (left === START_PAGE || right === START_PAGE) {
      return left === START_PAGE ? -1 : 1;
    }
    return left.localeCompare(right);
  });
  const urls = [];
  for (const page of pages) {
    const owners = entries.filter((entry) => entry.pages.includes(page));
    const links = owners.map(
      ({ language }) => `<xhtml:link rel="alternate" hreflang="${language.tag}" href="${escapeHtml(canonicalUrl(siteUrl, language.code, page))}"/>`,
    );
    if (owners.some(({ language }) => language.code === SOURCE_CODE)) {
      links.push(`<xhtml:link rel="alternate" hreflang="x-default" href="${escapeHtml(canonicalUrl(siteUrl, SOURCE_CODE, page))}"/>`);
    }
    const linkLines = links.map((link) => `    ${link}`).join('\n');
    for (const { language } of owners) {
      const location = escapeHtml(canonicalUrl(siteUrl, language.code, page));
      urls.push(`  <url>\n    <loc>${location}</loc>\n${linkLines}\n  </url>`);
    }
  }
  const xml = [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">',
    ...urls,
    '</urlset>',
    '',
  ].join('\n');
  fs.writeFileSync(path.join(out, 'sitemap.xml'), xml);
}

module.exports = {
  GOOGLE_SITE_VERIFICATION,
  NOT_FOUND_PAGE,
  PREVIEW,
  START_PAGE,
  headTags,
  jsonLdScript,
  readMetadata,
  rewriteIndexLinks,
  writeSitemap,
};
