[English](../features.md) · [Polski](../pl/features.md) · [Deutsch](../de/features.md) · [Español](../es/features.md) · [Français](../fr/features.md) · [Italiano](../it/features.md) · [Nederlands](../nl/features.md) · **Português (Brasil)** · [Українська](../uk/features.md)

# Recursos

## Jogos

Vinte e três jogos em dez famílias, um só programa, um só conjunto de teclas:

- **Klondike**: comprar 1 ou comprar 3.
- **Spider**: 1, 2 ou 4 naipes.
- **Família FreeCell**: FreeCell, Baker's Game, Eight Off e Seahaven Towers.
- **Pirâmide**: relaxada ou clássica.
- **Família Yukon**: Yukon, Paciência russa, Alasca, Moosehide e Australiana.
- **Família Escorpião**: Escorpião, Vespa e Três ratos cegos.
- **Golf**: limpe sete colunas jogando as cartas no descarte, um valor acima ou abaixo de cada vez.
- **TriPeaks**: limpe os três picos no descarte, um valor acima ou abaixo de cada vez.
- **Canfield**: monte quatro fundações a partir de um valor base; uma reserva de 13 cartas preenche as colunas vazias.
- **La Belle Lucie**: organize dezoito leques abertos em ordem decrescente no mesmo naipe, com duas redistribuições.

O menu de jogos lista os jogos sob títulos de família que se recolhem e se expandem, marca os populares com uma
estrela, guarda seus favoritos em uma lista própria e encontra um jogo enquanto você digita o nome dele. As regras de
cada jogo estão na janela de ajuda (`i`, "Como jogar") e, com mais detalhes, na
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (em inglês).

### Opções de regra

Dez linhas em Configurações, Jogabilidade, mudam as regras do próximo jogo: Klondike: passagens do monte (Sem limite, 3
ou 1) e Klondike: coluna vazia (Só Rei ou Qualquer carta), a regra de distribuição do Spider (Primeiro encher colunas ou
Mesmo com coluna vazia), as células livres do FreeCell (1 a 4, para FreeCell e Baker's Game), Golf: Rei e Ás, Golf: sobre
um Rei, TriPeaks: Rei e Ás, Canfield: compra do monte, Canfield: mover colunas e La Belle Lucie: merci. Uma regra
alterada aparece na mesa. A busca de jogos vencíveis e a verificação "Vencível?" funcionam com toda opção de regra; as
partidas selecionadas são avaliadas para as regras padrão.

## Distribuições: sementes, jogos vencíveis e dificuldade

Toda distribuição tem uma **semente**. Copie-a com `c` para repetir a distribuição ou compartilhá-la.

- **Apenas jogos vencíveis.** Um novo jogo pode esperar por uma distribuição que o resolvedor integrado comprovou como
  vencível. O resolvedor conhece cada carta, então "vencível" significa que a distribuição pode ser vencida, não que
  seja fácil. Ligue ou desligue com `w` no menu de jogos ou em Configurações, Jogabilidade. O menu de jogos marca
  os jogos que não têm essa busca.
- **Vencível?** Durante o jogo, `w` faz ao resolvedor duas perguntas de uma vez e mostra as duas respostas na mesa: se
  esta distribuição pode ser vencida (`Este jogo:`) e se ela ainda pode ser vencida de onde você está (`Daqui:`). Cada
  resposta é vencível, não vencível ou incerto, com um sinal além de uma cor.
- **Novo jogo com semente.** Escolha primeiro o jogo, depois de onde vem a semente: digitar uma, escolher uma das
  distribuições que você já jogou (a mais recente primeiro, com o resultado e o tempo), deixar o jogo sortear uma delas
  ou pegar uma das **partidas selecionadas**.
- **Cinco níveis de dificuldade.** Todo jogo exceto La Belle Lucie oferece três partidas selecionadas para cada
  nível, de muito fácil a muito difícil. Todas são comprovadamente vencíveis. Os níveis vêm de medições: quanto trabalho
  o resolvedor precisou, quão longa é a linha vencedora e se seguir apenas as dicas basta para vencer a distribuição.

Jogos vencíveis, a verificação "Vencível?" e as partidas selecionadas funcionam em todos os jogos, exceto em
La Belle Lucie.

## Ajuda durante o jogo

- **Painel guia** (`g`): os dados do jogo, o objetivo, as teclas (marcando as que funcionam agora) e os gestos do mouse.
  A partir de 130 colunas, ele fica ao lado da mesa, com um botão **Novo jogo** no topo; em terminais mais estreitos,
  abre em uma janela.
- **Painel de movimentos** (`v`): as ações do jogo com suas teclas, marcadas quando funcionam agora, e o motivo quando não
  funcionam (quando há altura suficiente, ou na janela própria do painel). A ação do monte chama-se "Virar monte" aqui,
  no guia e na linha `Faça:` sob a mesa.
- **Dicas** (`h`): o jogo marca uma jogada na mesa e a nomeia. Por padrão as dicas usam apenas o que o jogador pode ver;
  **Conhecimento das dicas** pode permitir o conhecimento completo. **Melhor jogada (vê ocultas)** (`b`) é a jogada
  vencedora que o resolvedor encontra: ela olha as cartas ocultas e conta como dica.
- **Jogadas rápidas**: `a` envia as cartas sob o cursor para o melhor destino, `e` faz o mesmo com a carta do topo do
  descarte de qualquer ponto da mesa, e um clique duplo funciona como `a`. As jogadas rápidas podem ser desligadas em
  Configurações ou nas opções rápidas (`o`), se você preferir colocar cada carta sozinho.
- **Tecla descarte (`e`)**: Automático (o melhor destino, como acima), Semiautomático (sobre o monte sob o cursor, se ele
  aceitar a carta) ou Desligado. Ela é definida em Configurações, Jogabilidade, e nas opções rápidas.
- **Conclusão automática**: quando a vitória é certa, as jogadas restantes são feitas para você. Pode ser desligada; `f`
  então conclui o jogo assim que a vitória é certa.
- **Sem jogadas restantes**: quando um jogo não tem jogada legal, uma janela oferece desfazer, reiniciar e um novo
  jogo. Pode ser desligada em Configurações, Jogabilidade e nas opções rápidas; a mesa então diz que o jogo não
  pode mais ser vencido e nomeia essas teclas, e uma dica (`h`) abre a janela.
- **Desfazer e refazer** (`u`, `r`), com uma opção para jogar sem desfazer.
- **Exportar a partida** (`x`): salva a partida que você está jogando como um arquivo que uma pessoa ou uma IA pode
  ler, na pasta `snapshots`, ao lado do jogo salvo. A linha sob a mesa mostra o nome do arquivo. Em
  Configurações, Jogabilidade, você escolhe a visão e o formato. A visão Jogador contém apenas o que você pode ver na
  mesa; a visão Completa inclui também as cartas viradas para baixo, o monte em ordem, a semente e todas as jogadas. O
  formato é JSON ou TOML, com os mesmos dados.

## Teclado e mouse

Cada ação funciona com o teclado e com o mouse. Clique em uma carta para pegá-la e em um destino para soltá-la, dê um
clique duplo para uma jogada rápida, arraste uma carta até o destino, clique com o botão direito para devolvê-la. Os
rodapés das telas e botões de atalho como Novo jogo ou Fechar mostram sua tecla, e a aba ativa de uma janela nunca se
parece com o botão em foco. A janela de ajuda (`?`) lista todas as teclas; ela também pode ficar ancorada na lateral da
tela (`d`). `q` pergunta se você quer sair, em qualquer tela.

## Configurações

Configurações tem cinco abas:

- **Populares** abre primeiro e reúne as configurações alteradas com mais frequência: idioma, tema, baixa visão, tamanho
  das cartas, estilo das faces, som, música e conclusão automática.
- **Cartas** guarda tudo sobre as cartas: estilos de face e de verso, a cor das faces, o baralho de quatro cores, a cor
  dos versos, o tamanho das cartas, a mesa, o alcance da aura e as marcas de destino.
- **Tela** guarda tudo sobre a janela: idioma, baixa visão, tema, visão de cores, tamanho da interface, movimento
  reduzido, símbolos, profundidade de cor, tela cheia e tamanho da janela, a fonte oXySol, a fonte e o tamanho dela, e a
  prioridade do processo.
- **Som** guarda o timbre, o som geral, um interruptor e um nível para música e para os efeitos de jogo, de vitória e de
  menu, os gêneros musicais, onde a música toca, se a música suaviza na vitória e as celebrações de vitória. O timbre muda
  o som de cada efeito e de cada peça; os gêneros escolhem quais peças tocam. O botão no fim de uma linha toca uma
  amostra, e outro clique a interrompe; `p` faz o mesmo com a linha escolhida.
- **Jogabilidade** guarda as ajudas: os painéis guia e de movimentos, a conclusão automática, a jogada rápida, a tecla
  descarte, o diálogo sem jogadas, o conhecimento das dicas, a memória do monte, só distribuições vencíveis, a visão e o formato da partida exportada, as dez
  [opções de regra](#opções-de-regra) e a limpeza
  do histórico e das estatísticas.

Uma prévia ao lado da lista mostra uma mudança antes de você mantê-la em Populares, Cartas e Tela. A lista fica no
lugar enquanto você muda um valor. Som e Jogabilidade não têm prévia e centralizam a lista.

## Cartas e mesa

- **Nove estilos de face**: Internacional, Francês, Alemão, Italiano, Espanhol, Português, Suíço, Húngaro e Russo, cada um com
  seus próprios símbolos de naipe ou letras das figuras.
- **Dois estilos de verso** (Treliça e Ornamento) e a **cor dos versos** do tema, Monokai ou Dracula.
- **Cor das faces**: a do tema, branco, marfim, cinza claro ou escuro.
- **Cor da mesa**: a do tema, feltro verde, azul, vermelho, cinza, marrom ou preto. **Textura da mesa**: lisa, feltro ou
  pautada.
- **Tamanho das cartas**: aumente as cartas com `]` e diminua com `[`; `0` volta ao tamanho automático que cabe na
  janela. Colunas longas se aproximam para que a última carta fique sempre totalmente visível, e as cartas só diminuem
  quando aproximar as colunas não basta.

## Temas e acessibilidade

Sete temas: **Escuro** e **Claro** para o jogo do dia a dia, **Alto contraste** para baixa visão, **Monokai**,
**Dracula**, **Nord** e **Gruvbox**. Cada um é mostrado aqui na mesma posição.

![O tema Escuro](../img/pt/theme-dark.svg)

![O tema Claro](../img/pt/theme-light.svg)

![O tema Alto contraste](../img/pt/theme-high-contrast.svg)

![O tema Monokai](../img/pt/theme-monokai.svg)

![O tema Dracula](../img/pt/theme-dracula.svg)

![O tema Nord](../img/pt/theme-nord.svg)

![O tema Gruvbox](../img/pt/theme-gruvbox.svg)

- **Baixa visão.** Um único interruptor, oferecido na primeira execução e em Configurações: contraste de texto de pelo
  menos 7:1 em qualquer tema, as maiores cartas que couberem, uma aura grossa, valor e naipe em negrito, marcas de foco
  e de destino maiores e, no console clássico do Windows, uma fonte maior. Cada parte continua ajustável, e desligar o
  modo restaura suas configurações anteriores.
- **Visão de cores.** Modos para protanopia, deuteranopia, tritanopia e monocromático mudam as cores para que o que você
  precisa distinguir continue distinguível. O **baralho de quatro cores** dá a cada naipe a sua própria cor: espadas
  pretas, copas vermelhas, ouros azuis e paus verdes.
- **A cor nunca é o único sinal.** Os naipes são símbolos (♠ ♥ ♦ ♣) ao lado do valor, o item em foco leva um símbolo, as
  cartas pegas e os destinos têm marcas próprias, os resultados de vencibilidade trazem √, × ou ?, e duas linhas sob a
  mesa dizem em palavras onde está o cursor (`Agora:`) e o que você pode fazer ali (`Faça:`). A
  [página de acessibilidade](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) da wiki
  tem os detalhes.

## Estatísticas

A tela de estatísticas mostra os resultados de cada jogo (vitórias, séries, melhor tempo e menos jogadas) e o histórico
de cada partida, da mais recente para a mais antiga e no seu horário local. Pelo histórico você pode jogar uma semente
novamente, copiá-la ou pedir ao resolvedor que verifique se uma partida era vencível.

## Conquistas

São 23 conquistas para obter: o primeiro jogo, a primeira vitória, o primeiro reinício, a vitória após reinício, dez
vitórias, vencer cada variante de uma família, começar cada variante, vitórias seguidas e no total, e uma vitória sem
dicas ou desfazer. Quando você obtém uma, um aviso com o ícone e o nome dela aparece por alguns segundos na parte de baixo da tela, e a mais recente fica no canto superior direito do menu principal e da mesa quando há espaço. A tela
de Conquistas no menu principal lista todas com a condição e a data em que cada uma foi obtida; uma que ainda não foi
obtida mostra `·` e "Ainda não", então a diferença não depende da cor.

## Console do Windows

No Windows, um jogo iniciado com um clique duplo, ou com `oxysol -n`, tem a própria janela de console. Ele abre em tela
cheia por padrão, e em modo janela você pode escolher o tamanho em Configurações: Pequeno (130x40), Médio (195x60) ou
Grande (260x80). Um jogo iniciado em um console que já está aberto deixa esse console como está. No console clássico do
Windows, Ctrl+Mais, Ctrl+Menos e Ctrl+0 mudam o tamanho da fonte do console; outros terminais ampliam com as próprias
teclas.

## Idiomas

O jogo está disponível em nove idiomas: inglês, polonês, alemão, espanhol, francês, italiano, holandês, português do
Brasil e ucraniano. Escolha um com o seletor de bandeiras no canto superior esquerdo do menu principal, ou em
Configurações; a mudança vale na hora. Este site está disponível nos mesmos nove idiomas.

## O que ainda não é

oXySol é uma versão de pré-lançamento. Espere algumas arestas e conte para nós no
[rastreador de problemas](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
