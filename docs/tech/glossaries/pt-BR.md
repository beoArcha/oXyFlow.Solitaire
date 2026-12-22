# Brazilian Portuguese Glossary (pt-BR)

Brazilian Portuguese texts in oXySol must use this glossary for consistency.

| English | Brazilian Portuguese | Notes |
|---|---|---|
| deal (A), one arrangement | partida | Uma partida com uma semente; `Vencível` significa que dá para vencê-la |
| deal (B), to deal | distribuir / distribuição | Distribuir cartas, também uma nova fileira no Spider |
| winnable | vencível | Vencível de forma comprovada; estatísticas: `Vencível` |
| solitaire (a game) | paciência | Nome do gênero em português; `Paciência de escritório`; nos nomes: `Paciência russa`, `paciência australiana` |
| foundation | fundação | Base de destino do ás ao rei por naipe (Plural: fundações) |
| tableau / column | coluna | Pilha de jogo na mesa (Plural: colunas) |
| stock | monte | Pilha de compras / reserva de cartas |
| turn the stock | virar | Virar o monte (`virar monte`) |
| waste | descarte | Cartas abertas viradas do monte |
| free cell | célula livre | Espaço temporário em FreeCell (Plural: células livres) |
| reserve | reserva | Lugares de reserva em Três ratos cegos (nome: `Reserva {number}`, curto: `R{number}`); também a reserva de 13 cartas de Canfield |
| run | sequência | Sequência ordenada de cartas |
| run size | sequência | Quantidade de cartas movidas juntas (Barra de ações: `+/-: sequência`). A mesma palavra serve para run e run size |
| pile (generic) | monte | Qualquer pilha do tabuleiro; a mesma palavra serve para stock e pilha genérica (`board.toml`: `error.no_such_pile`, `status.waste_target_rejects`, `moves.reason.target_rejects`). O locale ainda usa `pilha` em `rules.toml`: `control.select` |
| goal | objetivo | Título do guia e das regras |
| target | destino | Lugar para onde uma carta carregada pode ir |
| restart (a game) | reiniciar | Reiniciar a partida (Cabeçalho: `Reinícios: {count}`, Botão: `Reiniciar`) |
| win without a restart | sem reinício | Coluna de estatísticas: `Sem reinício` |
| no undo | sem desfazer | Cabeçalho e estatísticas: `Sem desfazer` |
| undo / redo | desfazer / refazer | Desfazer ou refazer jogadas |
| win rate | Taxa % | Coluna de estatísticas |
| best time | Melh. tempo | Coluna de estatísticas abreviada para caber em 100 colunas |
| fewest moves | Menos jog. | Coluna de estatísticas abreviada para caber em 100 colunas |
| unknown (solvable?) | incerto | Solubilidade não decidida; cabeçalho: `{sign} incerto`; legenda: `incerto`. O locale ainda usa `indefinida` em `board.toml`: `status.winnable_deal_unknown` e `indefinido` em `status.winnable_here_unknown` |
| not checked | não verificado | Solubilidade não verificada; legenda das estatísticas: `não verificado` (`stats.legend.unchecked`) |
| Page Up / Page Down | Pg Up / Pg Dn | Teclas: `Pg Up`, `Pg Dn`; rodapé: `{up}/{down}/{page_up}/{page_down}: rolar` |
| rejected move | Jogada inválida: … | Prefixo de `board.error.*`; mantenha a mensagem curta para a linha `Agora: {text}` |
| hints and help | dicas e ajuda | Grupo em Configurações |
| hint | dica | Sugestão de jogada |
| help | ajuda | Janela de teclas e regras; a dica é uma recomendação de jogada |
| Settings (the screen) | Configurações | Tela de configurações |
| target marks | marcas de destino | Indicadores de destinos válidos |
| quick options | opções rápidas | Painel de opções durante o jogo |
| face-up / face-down | aberta / oculta | Estado das cartas; virar para cima / virar para baixo |
| pick up / drop / put back | pegar / soltar / devolver | Ações de movimentação de cartas |
| move (noun) | jogada | Uma jogada (plural: jogadas); cabeçalho: `Jogadas: {moves}`. O locale ainda usa `movimentos` em `common.toml`: `dialog.win_moves`, `help.toml`: `group.board` e `rules.toml`: `section.moves` |
| draw | comprar | Comprar uma carta do monte: `Compre uma carta do monte`; `Comprar do monte`. O locale ainda usa `tiradas` em `rules.toml`: `klondike.layout_2` e `pyramid.layout_2` |
| seed | semente | Valor numérico aleatório para a distribuição da partida |
| quick move | jogada rápida | Envio direto para o melhor destino |
| suit | naipe | Um dos quatro naipes (paus, ouros, copas, espadas); cartas: ás, valete, dama, rei |
| rank | valor | O valor da carta: `seu valor for um acima ou um abaixo`; `Valores: ás 1, valete 11, dama 12, rei 13` |
| color (red or black) | cor | Distinto de `naipe` (suit): `cores alternadas`, por exemplo `um 6 vermelho sobre um 7 preto` |
| Spider | Spider | Inalterado |
| Pyramid | Pirâmide | Com acento circunflexo em português |
| Scorpion | Escorpião | Nome do animal e do jogo em português |
| Wasp | Vespa | Nome do animal em português |
| Three Blind Mice | Três ratos cegos | Traduzido, como nas outras traduções |
| Russian Solitaire | Paciência russa | Nome habitual; nas regras: `A paciência russa` |
| Australian | Australiana | Adjetivo sozinho; nas regras: `paciência australiana` |
| Klondike | Klondike | Inalterado |
| FreeCell | FreeCell | Inalterado |
| Baker's Game | Baker's Game | Inalterado |
| Eight Off | Eight Off | Inalterado |
| Seahaven Towers | Seahaven Towers | Inalterado |
| Yukon | Yukon | Inalterado |
| Alaska | Alasca | Forma portuguesa; nas regras: `paciência Alasca` |
| Moosehide | Moosehide | Inalterado |
| Golf | Golf | Inalterado |
| TriPeaks | TriPeaks | Inalterado |
| Draw 1 / Draw 3 | 1 carta / 3 cartas | Modo de compra no Klondike |
| Relaxed / Classic | relaxada / clássica | Variantes de Pirâmide |
| tab (UI) | aba | Aba da interface (Tecla do teclado: Tab) |
| dock (help window) | ancorar | Ancorar a janela de ajuda lateralmente |
| achievement | conquista | Tela: `Conquistas` |
| statistics | estatísticas | Tela: `Estatísticas` |
| streak | série | Coluna de estatísticas: `Série` (`Melhor série`); nas conquistas: `vitórias seguidas` |
| assisted | assistido | Coluna de estatísticas: `Assist.`; etiqueta: `assistido` |
| low vision | baixa visão | Modo de acessibilidade: `Baixa visão`; `Modo baixa visão?` |
| guide (panel) | guia | Painel lateral com dicas para a carta em foco e as teclas (`Painel guia`; `Guia`) |
