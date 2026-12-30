# Monte Carlo

## Objetivo

Remova todas as 52 cartas em pares. Monte Carlo remove pares de mesmo valor; Monte Carlo Treze remove pares que somam 13 e um rei sozinho. Nestor remove pares de mesmo valor que não precisam ser vizinhos.

## Distribuição

- Monte Carlo e Monte Carlo Treze: vinte e cinco cartas abertas formam uma grade 5x5. As outras 27 cartas ficam ocultas no monte.
- Monte Carlo e Monte Carlo Treze: os pares removidos vão para o monte de removidas ao lado da grade. Não há descarte e o monte passa uma única vez.
- Nestor tem outro tabuleiro: oito colunas de seis cartas abertas, sem valor repetido em uma coluna, e quatro cartas de reserva acima delas. Não há monte de compras.

## Movimentos

- Em Monte Carlo, escolha uma carta vizinha de mesmo valor para remover ambas. Em Monte Carlo Treze, escolha uma carta vizinha para que os valores somem 13; um rei é removido sozinho com uma escolha. Duas cartas se tocam na horizontal, na vertical ou na diagonal.
- Monte Carlo e Monte Carlo Treze: a qualquer momento após remover pelo menos um par, pressione s ou clique no monte ou no botão Compactar para compactar as cartas.
- Monte Carlo e Monte Carlo Treze: compactar avança as cartas restantes em ordem de leitura (da esquerda para a direita, linha por linha) e preenche os espaços livres no fim com o monte.
- Monte Carlo e Monte Carlo Treze: com o monte vazio ainda é possível compactar para aproximar as cartas restantes, até remover as 52 ou não restarem pares vizinhos.
- Em Nestor, escolha duas cartas livres quaisquer de mesmo valor: a última carta de uma coluna ou uma carta de reserva. Elas não precisam ser vizinhas e não há espaços para compactar.

## Controles

- **Esquerda/Direita/Cima/Baixo** — Mova o cursor. Cima e Baixo também escolhem uma carta na coluna.
- **Enter / Espaço** — Escolha uma carta e depois uma carta vizinha para remover o par. Em Nestor as cartas não precisam ser vizinhas.
- **Esc** — Cancele as cartas que você pegou ou saia do jogo.
- **s** — Monte Carlo e Monte Carlo Treze: compacta as cartas em ordem de leitura e preenche a grade com cartas do monte.
- **a** — Envie as cartas sob o cursor para o melhor destino.
- **u / Ctrl+Z** — Desfaça a última jogada.
- **h** — Destaque uma jogada que você pode fazer.
- **w** — Pergunta ao solucionador se a partida, e a posição daqui, pode ser vencida com todas as cartas conhecidas.

Com o mouse: clique em uma carta e depois na que forma par com ela; clique duplo remove um par quando há só uma opção, e em Monte Carlo Treze um rei sai com um clique. Monte Carlo e Monte Carlo Treze: clique no monte ou no botão Compactar para compactar as cartas.

## Dicas

- Antes de compactar, veja se tirar mais um par coloca outro par lado a lado depois do deslocamento.
- Em Monte Carlo, quando três cartas do mesmo valor se tocam, escolha o par que deixa a terceira perto de outra igual ao compactar.
- Travou? Pressione h para uma dica ou u para desfazer uma jogada.
- Em Monte Carlo Treze, um rei sai sempre na hora. Se uma carta tem duas vizinhas que somam 13 com ela, pense qual remoção a compactação reúne melhor.
- Em Nestor, comece pelos pares que descobrem as colunas mais longas e guarde as cartas de reserva para um valor travado.

## Opções das regras

- **Compactar cartas (Monte Carlo, Monte Carlo Treze)**
  - Automaticamente — Monte Carlo e Monte Carlo Treze: as cartas se compactam sozinhas logo após remover cada par. Monte Carlo e Monte Carlo Treze: com o monte vazio, as cartas continuam se compactando sozinhas após cada par, até remover as 52 cartas ou não restarem pares vizinhos.
- **Cartas de reserva (Nestor)**
  - Só a última — Nestor tem outro tabuleiro: oito colunas de seis cartas abertas, sem valor repetido em uma coluna, e quatro cartas de reserva em fila acima delas (só a última restante fica livre). Não há monte de compras. Em Nestor, escolha duas cartas livres quaisquer de mesmo valor: a última carta de uma coluna ou a última carta de reserva restante. Elas não precisam ser vizinhas e não há espaços para compactar.
