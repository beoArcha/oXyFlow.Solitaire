# Perguntas

## Instalar, atualizar e remover

### Como instalar, atualizar ou remover o jogo?

A [página de download](install.md) tem os passos para Windows, Mac e Linux.

### O Windows ou o macOS avisa sobre o arquivo. É seguro?

O aviso aparece porque o arquivo não é assinado: um certificado custa dinheiro e o jogo é grátis. Para ter certeza de
que o seu arquivo é o que publicamos, compare com a lista de checksums na
[página de download](install.md#good-to-know). Todo o
[código-fonte](https://github.com/beoArcha/oXyFlow.Solitaire) é público.

### Por que não há som no Linux?

A versão sem instalação não tem som. Instale o pacote `.deb` ou `.rpm` em vez disso. Também não há som em uma conexão remota
(SSH).

### O jogo precisa da internet?

Não. Ele nunca se conecta a nada, e não há anúncios nem conta.

## A janela

### Aparece “Terminal muito pequeno”

O jogo precisa de 100 colunas e 30 linhas. Aumente a janela, ou diminua o texto com <kbd>Ctrl</kbd>+<kbd>-</kbd> (no
Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Vejo quadrados ou pontos de interrogação no lugar dos sinais de cartas

Sua fonte não tem esses sinais. Em Configurações, Tela, ponha **Símbolos** em **ASCII**, ou inicie o jogo com
`oxysol --ascii`. Assim ele usa apenas letras e sinais simples.

### As cores parecem erradas

Em Configurações, Tela, ponha **Profundidade de cor** em 256 ou 16 cores. O jogo também funciona com 16 cores. Não
testamos em um terminal sem nenhuma cor.

### Como mudar o idioma?

Clique na bandeira no canto superior esquerdo do menu principal, ou use Configurações. O idioma muda na hora.

## Partidas {#deals}

### Como jogar a mesma partida de novo, ou enviá-la para alguém?

Cada partida tem um número, a **semente**. Pressione `c` durante um jogo para copiá-la. A outra pessoa escolhe
**Novo jogo com semente** no menu principal, seleciona o mesmo jogo e digita o número. Assim as cartas são as mesmas
em qualquer computador. Se você mudou as regras em Configurações, a outra pessoa deve mudá-las do mesmo jeito.

Para jogar de novo uma das suas partidas antigas, escolha **Novo jogo com semente** e depois **Sementes jogadas**, ou
encontre-a em Estatísticas.

### O que “vencível” significa?

O jogo encontrou um jeito de vencer a partida, jogada por jogada. Ele conhece cada carta, inclusive as ocultas, então uma
partida vencível ainda pode ser difícil para quem não as vê.

### Como obter só partidas vencíveis?

Pressione `w` na lista de jogos, ou ligue **Só partidas vencíveis** em Configurações, Jogabilidade. Durante um jogo,
`w` diz se a partida podia ser vencida desde o começo e se você ainda pode vencer agora.

### Por que às vezes aparece “indefinida”?

Algumas partidas são difíceis demais para verificar em um tempo razoável. “Indefinida” significa que não se sabe a
resposta, não que a partida está perdida. La Belle Lucie não tem essa verificação.

### As dicas trapaceiam?

Não, a menos que você permita. Uma dica (`h`) sabe só o que você pode ver. **Conhecimento das dicas** em Configurações,
Jogabilidade permite que ela conheça cada carta, ou só as regras. A tecla `b` mostra uma jogada vencedora e sempre
olha as cartas ocultas.

## Seus dados

### Onde estão meus jogos e configurações? {#files}

Em uma pasta no seu computador:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Sem instalar, em todo sistema:** a pasta `data` ao lado do jogo

### Como mover meus jogos para outro computador?

Feche o jogo nos dois computadores e depois copie a pasta inteira.

### Como apagar minhas estatísticas?

Escolha **Limpar histórico e estatísticas** em Configurações, Jogabilidade. Um jogo que você não terminou é mantido.
