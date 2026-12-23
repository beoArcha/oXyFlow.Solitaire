(function () {
  'use strict';

  var SOURCE_LANGUAGE = 'en';
  var CLOSED_KEY = 'oxysol-suggestion';
  var CLOSED = 'closed';
  var SYSTEM_NAMES = { windows: 'Windows', mac: 'Mac', linux: 'Linux' };
  var LIKE_BUTTONS = '#sidebar-toggle, .chapter .toggle';

  /** The first language of the browser that the site offers; a region or a script does not matter. */
  function pickLanguage(wanted, offered) {
    for (var index = 0; index < wanted.length; index += 1) {
      var language = String(wanted[index]).toLowerCase().split(/[-_]/)[0];
      if (language === SOURCE_LANGUAGE) {
        return SOURCE_LANGUAGE;
      }
      var code = offered.find(function (one) { return one.split('-')[0] === language; });
      if (code) {
        return code;
      }
    }
    return SOURCE_LANGUAGE;
  }

  /** An iPad calls itself a Mac, but no Mac has a touch screen. */
  function systemOf(browser) {
    var agent = browser.userAgent || '';
    if (/Android|iPhone|iPad|iPod/.test(agent) || (/Macintosh/.test(agent) && browser.maxTouchPoints > 1)) {
      return 'phone';
    }
    if (/Windows/.test(agent)) {
      return 'windows';
    }
    if (/Macintosh/.test(agent)) {
      return 'mac';
    }
    return /Linux|X11/.test(agent) ? 'linux' : '';
  }

  /** A browser that blocks storage only shows the suggestion again. */
  function wasClosed() {
    try {
      return localStorage.getItem(CLOSED_KEY) === CLOSED;
    } catch (error) {
      return false;
    }
  }

  function rememberClosed() {
    try {
      localStorage.setItem(CLOSED_KEY, CLOSED);
    } catch (error) {
      return;
    }
  }

  function suggestLanguage() {
    var offers = Array.from(document.querySelectorAll('.suggestion'));
    var codes = offers.map(function (offer) { return offer.dataset.code; });
    var code = pickLanguage(navigator.languages || [navigator.language], codes);
    var offer = offers[codes.indexOf(code)];
    if (!offer || wasClosed()) {
      return;
    }
    offer.hidden = false;
    offer.querySelector('button').addEventListener('click', function () {
      offer.hidden = true;
      rememberClosed();
    });
  }

  function nameSystem(system) {
    var button = document.querySelector('.cta .button');
    var name = SYSTEM_NAMES[system];
    if (button && name) {
      button.textContent = button.dataset.for.replace('{system}', name);
    }
  }

  /** Puts the visitor's system first on the download page, or says that a phone cannot run the game. */
  function showSystem(system) {
    var phone = document.getElementById('phone');
    if (phone) {
      phone.hidden = system !== 'phone';
    }
    var section = document.querySelector('.system#' + (SYSTEM_NAMES[system] ? system : 'none'));
    if (!section) {
      return;
    }
    var mark = document.createElement('p');
    mark.className = 'mark';
    mark.textContent = section.dataset.yours;
    section.prepend(mark);
    section.parentNode.prepend(section);
  }

  /** mdBook folds the pages below a chapter with a bare link, which no keyboard reaches and no reader names. */
  function nameFolds() {
    document.querySelectorAll('.chapter .toggle').forEach(function (toggle) {
      var item = toggle.parentNode;
      var showState = function () {
        toggle.setAttribute('aria-expanded', String(item.classList.contains('expanded')));
      };
      toggle.tabIndex = 0;
      toggle.setAttribute('role', 'button');
      toggle.setAttribute('aria-label', item.querySelector('a').textContent);
      toggle.addEventListener('click', showState);
      showState();
    });
  }

  function closeMenu(focus) {
    var menu = document.querySelector('.language-menu[open]');
    if (!menu) {
      return;
    }
    menu.open = false;
    if (focus) {
      menu.querySelector('summary').focus();
    }
  }

  function onKey(event) {
    if (event.key === 'Escape') {
      closeMenu(true);
    }
    if ((event.key === 'Enter' || event.key === ' ') && event.target.matches(LIKE_BUTTONS)) {
      event.preventDefault();
      event.target.click();
    }
  }

  function onClick(event) {
    if (!event.target.closest('.language-menu')) {
      closeMenu(false);
    }
  }

  if (typeof module !== 'undefined') {
    module.exports = { pickLanguage: pickLanguage, systemOf: systemOf };
    return;
  }
  suggestLanguage();
  nameFolds();
  nameSystem(systemOf(navigator));
  showSystem(systemOf(navigator));
  document.addEventListener('keydown', onKey);
  document.addEventListener('click', onClick);
})();
