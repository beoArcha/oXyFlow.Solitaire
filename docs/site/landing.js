(function (root) {
  'use strict';

  var DEFAULT_LANGUAGE = 'en';

  var LANGUAGES = Object.assign(Object.create(null), {
    en: {
      description: 'Twenty-three solitaire games for the terminal: Klondike, Spider, the FreeCell family, Pyramid, the Yukon family, the Scorpion family, Golf, TriPeaks, Canfield and La Belle Lucie, in one program, oxysol. It runs in any modern terminal and is played with the keyboard or the mouse.',
      links: ['Introduction', 'Features', 'Screenshots and animations', 'Install'],
      pages: ['en/index.html', 'features.html', 'gallery.html', 'install.html']
    },
    pl: {
      description: 'Pasjans w terminalu: dwadzieścia trzy gry — Klondike, Pająk, rodzina FreeCell, Piramida, rodzina Yukon, rodzina Skorpiona, Golf, TriPeaks, Canfield i La Belle Lucie — w jednym programie, oxysol. Działa w każdym nowoczesnym terminalu, a grać można klawiaturą lub myszą.',
      links: ['Wprowadzenie', 'Funkcje', 'Zrzuty ekranu i animacje', 'Instalacja'],
      pages: ['pl/index.html', 'pl/features.html', 'pl/gallery.html', 'pl/install.html']
    },
    de: {
      description: 'Solitär im Terminal: dreiundzwanzig Spiele — Klondike, Spider, die FreeCell-Familie, Pyramide, die Yukon-Familie, die Skorpion-Familie, Golf, TriPeaks, Canfield und La Belle Lucie — in einem Programm, oxysol. Es läuft in jedem modernen Terminal und wird mit der Tastatur oder der Maus gespielt.',
      links: ['Einführung', 'Funktionen', 'Screenshots und Animationen', 'Installation'],
      pages: ['de/index.html', 'de/features.html', 'de/gallery.html', 'de/install.html']
    },
    es: {
      description: 'Solitario en la terminal: veintitrés juegos — Klondike, Spider, la familia FreeCell, Pirámide, la familia Yukon, la familia Escorpión, Golf, TriPeaks, Canfield y La Belle Lucie — en un solo programa, oxysol. Funciona en cualquier terminal moderna y se juega con el teclado o el ratón.',
      links: ['Introducción', 'Funciones', 'Capturas de pantalla y animaciones', 'Instalación'],
      pages: ['es/index.html', 'es/features.html', 'es/gallery.html', 'es/install.html']
    },
    fr: {
      description: 'Le solitaire dans votre terminal : vingt-trois jeux — Klondike, Spider, la famille FreeCell, Pyramide, la famille Yukon, la famille Scorpion, Golf, TriPeaks, Canfield et La Belle Lucie — réunis dans un seul programme, oxysol. Il fonctionne dans tout terminal moderne et se joue au clavier ou à la souris.',
      links: ['Introduction', 'Fonctionnalités', 'Captures d’écran et animations', 'Installation'],
      pages: ['fr/index.html', 'fr/features.html', 'fr/gallery.html', 'fr/install.html']
    },
    it: {
      description: 'Il solitario nel terminale: ventitré giochi — Klondike, Spider, la famiglia FreeCell, Piramide, la famiglia Yukon, la famiglia Scorpione, Golf, TriPeaks, Canfield e La Belle Lucie — in un unico programma, oxysol. Funziona in qualsiasi terminale moderno e si gioca con la tastiera o con il mouse.',
      links: ['Introduzione', 'Funzionalità', 'Screenshot e animazioni', 'Installazione'],
      pages: ['it/index.html', 'it/features.html', 'it/gallery.html', 'it/install.html']
    },
    nl: {
      description: 'Drieëntwintig patiencespellen voor de terminal: Klondike, Spider, de FreeCell-familie, Piramide, de Yukon-familie, de Schorpioen-familie, Golf, TriPeaks, Canfield en La Belle Lucie, in één programma, oxysol. Het draait in elke moderne terminal en je speelt het met het toetsenbord of met de muis.',
      links: ['Inleiding', 'Functies', 'Schermafbeeldingen en animaties', 'Installeren'],
      pages: ['nl/index.html', 'nl/features.html', 'nl/gallery.html', 'nl/install.html']
    },
    'pt-br': {
      description: 'Vinte e três jogos de paciência para o terminal: Klondike, Spider, a família FreeCell, Pirâmide, a família Yukon, a família Escorpião, Golf, TriPeaks, Canfield e La Belle Lucie, em um único programa, oxysol. Roda em qualquer terminal moderno e se joga com o teclado ou o mouse.',
      links: ['Introdução', 'Recursos', 'Capturas de tela e animações', 'Instalação'],
      pages: ['pt-br/index.html', 'pt-br/features.html', 'pt-br/gallery.html', 'pt-br/install.html']
    },
    uk: {
      description: 'Пасьянс у терміналі: двадцять три гри — Klondike, Павук, родина FreeCell, Піраміда, родина Юкона, родина Скорпіона, Гольф, TriPeaks, Canfield і La Belle Lucie — в одній програмі, oxysol. Працює в будь-якому сучасному терміналі, грати можна клавіатурою або мишею.',
      links: ['Вступ', 'Можливості', 'Знімки екрана та анімації', 'Встановлення'],
      pages: ['uk/index.html', 'uk/features.html', 'uk/gallery.html', 'uk/install.html']
    }
  });

  var BY_LANGUAGE_PART = Object.assign(Object.create(null), { en: 'en', pl: 'pl', de: 'de', es: 'es', fr: 'fr', it: 'it', nl: 'nl', pt: 'pt-br', uk: 'uk' });

  function pickLanguage(languages) {
    var list = languages || [];
    for (var i = 0; i < list.length; i += 1) {
      var part = String(list[i]).toLowerCase().split(/[-_]/)[0];
      if (Object.prototype.hasOwnProperty.call(BY_LANGUAGE_PART, part)) {
        return BY_LANGUAGE_PART[part];
      }
    }
    return DEFAULT_LANGUAGE;
  }

  function browserLanguages(nav) {
    if (nav && nav.languages && nav.languages.length) {
      return nav.languages;
    }
    return nav && nav.language ? [nav.language] : [];
  }

  function render(doc, code) {
    var centre = doc.getElementById('lp-centre');
    if (!centre) {
      return;
    }
    var language = Object.prototype.hasOwnProperty.call(LANGUAGES, code) ? code : DEFAULT_LANGUAGE;
    var data = LANGUAGES[language];
    var description = doc.createElement('p');
    description.className = 'lp-desc';
    description.lang = language === 'pt-br' ? 'pt-BR' : language;
    description.textContent = data.description;
    var list = doc.createElement('ul');
    list.className = 'lp-links';
    list.lang = description.lang;
    data.links.forEach(function (label, index) {
      var item = doc.createElement('li');
      var anchor = doc.createElement('a');
      anchor.href = data.pages[index];
      anchor.textContent = label;
      item.appendChild(anchor);
      list.appendChild(item);
    });
    while (centre.firstChild) {
      centre.removeChild(centre.firstChild);
    }
    centre.appendChild(description);
    centre.appendChild(list);
    var flags = doc.querySelectorAll('.lp-flags a[hreflang]');
    Array.prototype.forEach.call(flags, function (anchor) {
      var current = anchor.getAttribute('data-code') === language;
      anchor.classList.toggle('lp-current', current);
      if (current) {
        anchor.setAttribute('aria-current', 'true');
      } else {
        anchor.removeAttribute('aria-current');
      }
    });
  }

  var api = { pickLanguage: pickLanguage, browserLanguages: browserLanguages, render: render, LANGUAGES: LANGUAGES };

  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
  if (root.document && root.document.getElementById('lp-centre')) {
    render(root.document, pickLanguage(browserLanguages(root.navigator)));
  }
})(typeof window !== 'undefined' ? window : {});
