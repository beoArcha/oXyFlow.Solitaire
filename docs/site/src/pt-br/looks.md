# Cartas, temas e som

Tudo nesta página está em **Configurações**. A aba **Populares** reúne o que as pessoas mudam com mais frequência. Nas
abas com imagens, uma prévia mostra como fica a sua escolha.

Cada mudança vale na hora e é salva na hora. A marca `•` fica ao lado de cada configuração que você mudou. Para voltar ao valor
padrão, pressione <kbd>Backspace</kbd> nessa linha ou clique na marca. **Redefinir todas as configurações**, na aba **Sistema**, faz isso
com todas. Ficam o idioma, a baixa visão, os favoritos, as estatísticas, as conquistas e o jogo salvo.

## Cartas

- **Nove estilos de faces:** internacional, francês, alemão, italiano, espanhol, português, suíço, húngaro e russo,
  cada um com os seus próprios sinais de naipe ou letras nos valetes, damas e reis.
- **Quatro estilos de versos:** Treliça, Carnaval, Ornamento e Bonecos de neve. A **Cor dos versos** é uma escolha à parte.
- **Cor das faces:** a cor do tema, branco, marfim, cinza claro ou escuro.
- **Baralho de quatro cores:** espadas pretas, copas vermelhas, ouros azuis e paus verdes.
- **Tamanho das cartas:** `]` deixa as cartas maiores, `[` menores e `0` deixa o jogo escolher o tamanho que cabe na
  janela.
- **Mesa:** a cor (a do tema, feltro verde, azul, vermelho, cinza, marrom ou preto) e a textura (lisa, feltro ou
  pautada).

## Temas

Um tema é um conjunto de cores para o jogo inteiro. São treze: Escuro, Claro, Alto contraste, Monokai, Dracula, Nord,
Gruvbox, Festas nevadas, Noite de fogos de artifício, Tokyo Night, Dia de Miami, Rio de dia e Veneza à noite. A maioria deles está nas
[imagens](gallery.md#themes).

Você também pode criar o seu: ponha um arquivo chamado `theme.toml` na
[pasta do jogo](questions.md#files). Ele então aparece na lista como **Personalizado**, se as cores dele forem fáceis
o suficiente de ler.

## A fonte das cartas {#card-font}

O jogo não precisa de uma fonte especial. Se você quiser imagens de cartas mais detalhadas, ele traz duas fontes:
**oXySol Mono**, uma fonte inteira para um terminal que só tem uma fonte, e **oXySol Symbols**, só as imagens das
cartas, para colocar atrás de uma fonte que você já tem.

1. **Instale as fontes.** Se você instalou o jogo, isso já foi feito. Se usa sem instalar, abra a pasta `fonts` ao lado
   do jogo e instale os arquivos `oXySolMono-Regular.ttf` e `oXySolSymbols-Regular.ttf`.
2. **Deixe o terminal usá-las.** No console clássico do Windows, ponha **Fonte oXySol** em Ligado em Configurações,
   Aparência; ele usa `oXySol Mono`. Em qualquer outro terminal, escolha `oXySol Mono` como fonte inteira ou mantenha
   sua fonte e coloque `oXySol Symbols` atrás dela.
3. **Ponha Símbolos em fonte oXySol** em Configurações, Aparência. O jogo mostra alguns sinais de cartas e pergunta se estão certos.
   Se você responder Não, nada muda.

## Som e música

A aba **Som** tem um interruptor e um volume para a música, os sons do jogo, da vitória e do menu.

- **Estilo do som:** Suave ou Retrô. Ele muda como cada som e cada música é tocado.
- **Música:** jazz, pop, electro, calma e festas de fim de ano. As músicas de fim de ano são canções de inverno e
  ficam desligadas até você ligá-las. A música toca só durante um jogo, ou também nos menus.
- **Celebração:** rufos de tambor, fanfarras, festas de fim de ano ou uma escolha aleatória.
- **Janela do player:** ouça cada música por inteiro.

Não há som na versão Linux sem instalação, nem quando você joga por uma conexão remota (SSH).
