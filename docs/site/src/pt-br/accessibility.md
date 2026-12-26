# Acessibilidade

Toda ação funciona com o teclado e quase todas também com o mouse, e a cor nunca é o único sinal de algo. Esta página
diz o que ajuda, onde encontrar cada coisa, e o que o jogo não pode fazer.

## Baixa visão

**Baixa visão** é um único interruptor. O jogo oferece isso na primeira vez que você abre, e está sempre em
Configurações, nas
abas Populares e Aparência. Ele define:

- o tema **Alto contraste**, com um contraste de pelo menos 7:1 para todo o texto, em qualquer tema que você escolha depois,
- as cartas maiores que cabem na janela, com valores e naipes em negrito,
- um brilho grosso e marcas maiores para a carta escolhida e os seus destinos,
- texto maior, no console clássico do Windows. Em outros terminais, use o zoom deles, geralmente <kbd>Ctrl</kbd>+<kbd>+</kbd>
  (no Mac <kbd>Command</kbd>+<kbd>+</kbd>).

Você ainda pode mudar cada um desses. Quando desliga o interruptor, suas configurações anteriores voltam.

## Visão de cores

- **Visão de cores** em Configurações, Aparência tem modos para protanopia, deuteranopia, tritanopia e monocromático. Eles
  substituem as cores que carregam um significado por cores fáceis de distinguir.
- O **Baralho de quatro cores** dá a cada naipe uma cor própria.

## Sinais e palavras ao lado das cores

- Os naipes são sinais (♠ ♥ ♦ ♣) ao lado do valor.
- O item escolhido tem uma marca (`►`), assim como as cartas que você pegou e os lugares para onde elas podem ir.
- A resposta para “Vencível?” também tem um sinal: `√` sim, `×` não, `?` incerto.
- Duas linhas embaixo da mesa dizem em palavras o que está acontecendo. `Agora:` nomeia a carta sob o cursor, por
  exemplo `Agora: Coluna 1: quatro de ouros`. `Faça:` lista as teclas que fazem algo neste momento.

## Teclado e mouse

- `?` ou <kbd>F1</kbd> abrem a lista de todas as teclas. Elas também estão na página [Controles](controls.md).
- `v` lista cada ação, diz quais funcionam agora e por que as outras não funcionam.
- Com o mouse, clique em uma carta e depois no seu destino, ou arraste. Um clique duplo envia para o melhor lugar.
- Nada exige rapidez. O relógio só marca o tempo, e `u` desfaz uma jogada.

## Menos movimento

**Movimento reduzido** em Configurações, Aparência para as animações. **Conclusão automática** ainda joga uma a uma as
últimas jogadas de um jogo ganho. Qualquer tecla interrompe, e você pode desativá-la em Configurações, Jogabilidade.

## O que ele não pode fazer

- **Leitores de tela:** nós não testamos o jogo com nenhum deles, então não podemos prometer que funciona. As linhas `Agora:`
  e `Faça:` são texto simples, mas a mesa é uma imagem feita de caracteres.
- **Voz e braile:** o jogo não tem suporte próprio.
- **Suas próprias teclas:** as teclas não podem ser mudadas.
- **Uma janela pequena:** o jogo precisa de 100 colunas e 30 linhas. Um texto muito grande pode não deixar espaço
  suficiente. Em uma janela menor, pressione `q` para sair.
- **Qualquer nível de som com o mouse:** o controle anda em passos de 5%. Para um nível intermediário, digite o número
  em Configurações, Som.
- **Contraste completo em 16 cores:** nas cartas claras, só os naipes pretos têm contraste completo, também em Baixa
  visão. Os outros ficam mais fracos com a cor das faces Cinza claro. O jogo verifica as cores RGB do seu próprio tema, não
  as 16 cores nomeadas.

Se algo impede você de jogar, [fale com a gente](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
