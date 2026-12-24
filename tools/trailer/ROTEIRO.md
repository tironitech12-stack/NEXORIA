# Trailer 2 de NEXORIA: roteiro

Horizontal 1920x1080, 39,3 s. Vertical 1080x1920, 32,1 s (corte curto; as cenas fora dele continuam no código, com compasso None no roteiro.py), reenquadrado plano a plano (posição, câmera e legenda próprias).
Os tempos vivem em `roteiro.py`: todo corte cai num compasso ou em meio compasso. Os protagonistas são moradores comuns do jogo:
Flora (flor no cabelo), o marido (ruivo de barba), a amiga que trai, o bando e os vizinhos. Não há figura mística.

| Horiz. | Vert. | Cena | Como se liga ao plano seguinte | Legenda | Música |
|---|---|---|---|---|---|
| 0,0 | 0,0 | A câmera desce pela fumaça até a fogueira do acampamento | ele se levanta para o trabalho | Tudo começa com uma fogueira. | Moinhos de vento |
| 3,2 | 2,4 | Machado na árvore, um golpe a cada dois tempos | o machado desce e o corte cai no impacto | Eles constroem com as próprias mãos. | |
| 5,5 | 3,9 | Flora crava a estaca; ele traz a tora | a armação vira o lote | (continua) | |
| 7,9 | 5,5 | O lote: barraca, cabana, casa de madeira, casa de tijolo | a fumaça do fogo vira a da chaminé, na mesma coluna | No mesmo chão, uma vida inteira. | |
| 14,2 | 9,5 | **Jogo**: o jogador escreve "Rouba a madeira do Davi." e Flora se recusa | conversa, depois vida na vila | Você aconselha. Eles decidem. | |
| 18,2 | 11,8 | Mercado: a moeda rola e cai do balcão | a moeda, no centro do quadro | | |
| 22,1 | 14,2 | A mesma moeda cai no cofre de quem manda | o gesto dá a ordem ao bando | Mas toda riqueza atrai quem quer tudo. | Armadilha |
| 26,0 | 17,1 | O bando cobra o tributo na porta de casa | a cobrança continua no jogo | O bando cobra. A vila paga. | |
| 29,8 | 20,0 | **Jogo**: Vera cobra Cora; a página Boatos conta (no jogo) | | | |
| 32,8 | 22,0 | O boato pula de boca em boca: moeda vira faca | o balão fica no mesmo ponto | Um boato corre a vila. | |
| 36,6 | 24,9 | A amiga diz onde ele mora e recebe por isso | ele passa ao fundo com o lampião | Uma amiga vende um segredo. | |
| 40,5 | 27,8 | O muro, a sombra dele e outra sombra; a luz se apaga | a brasa do pavio | | para com a luz; silêncio |
| 45,3 | 31,6 | A vela do túmulo acende no ponto da brasa; Flora deixa a flor | a luz passa para a tocha | Aqui, a morte é para sempre. | Nexoria (abertura) |
| 49,5 | 34,7 | A vila encara o bando, que vai embora; amanhece | o dia nasce sobre o mesmo lote | Vingança ou recomeço? | |
| 53,6 | 37,8 | O mesmo lote: tijolo, moderna, prédio baixo, prédio alto | a cidade desenhada, depois a do jogo | Da madeira ao concreto. | Nexoria (auge) |
| 59,8 | 42,0 | **Jogo**: os mesmos lotes mudam de fase a cada tempo da música | | | |
| 62,9 | 44,0 | Fábrica: a corrente corre no fio e acende um poste por tempo | os postes aparecem na janela | Do fogo à eletricidade. | |
| 66,0 | 46,1 | Computador: a tela desenha o foguete | o desenho enche o quadro | E de uma ideia… | |
| 70,2 | 48,2 | O foguete de verdade no lugar do desenho; decolagem no compasso | a coluna de fumaça | Até onde eles vão? | Moinhos de vento (auge) |
| 74,9 | 52,1 | Nuvens, estrelas | o ponto de luz | | |
| 78,1 | 54,5 | Noite no vale: toda a rua acesa, o moinho, o título no tempo forte | | A história é deles. O conselho é seu. | |

## Música (medido nos arquivos)
Moinhos 152 BPM, lá menor · Armadilha 124 BPM, sol menor · Nexoria 116 BPM, ré menor. As três começam em 0,400 s.
Cada troca cai no primeiro tempo do compasso: o último tempo da faixa que sai fecha num filtro grave e deixa só o eco sob a que entra.

## Arquivos
`roteiro.py` tempos e legendas · `palco.gd` câmera, luz, sombra, passo, casas · `atos.gd` as cenas · `filme.gd` grava o filme e as legendas ·
`cartela.gd` letras · `arte.py` e `arte_nova.py` pintam o que o jogo não tem em tamanho de cena · `som.py` trilha e efeitos ·
`checagem.py` sobreposição, área segura e tempo de leitura · `capturar.*`, `jogo.gd` e `recortes.py` gameplay real · `trailer.py` faz tudo.

## Gameplay real
`recortes.py <pasta com servidor.exe> capturar` sobe o servidor num mundo descartável (cenários de `docs/MORADIAS.md`) e guarda os pacotes;
`gravar` os devolve ao cliente do jogo e filma. Conselho, resposta, cobrança e notícia são decisões do servidor, sem edição.
Na filmagem só mudam a posição do painel e a câmera; ficam ocultos o resto do HUD e os nomes que se empilhariam.
Uma nova captura pode dar outra história: confira os instantes `s` de `RECORTES` com `fotos` antes de gravar.
Ordem: `recortes.py … capturar`, `recortes.py … gravar`, `TRAILER_FPS=60 python trailer.py --final`.
