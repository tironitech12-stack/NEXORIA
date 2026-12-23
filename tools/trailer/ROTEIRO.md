# Trailer de NEXORIA — roteiro

1920x1080, 60 fps, 75 s. Os tempos nascem dos compassos da trilha (`roteiro.py`): todo corte cai no compasso, no meio dele ou no tempo.
**A** = animação 2D original (`palco.gd`) · **J** = gameplay real (`jogo.gd`, o cliente do jogo recebendo os pacotes gravados do servidor).

## Silêncio e mistério (0,0 – 10,3 s · trilha "misterio")
| Tempo | | Plano |
|---|---|---|
| 0,0 | A | Noite no vale. A câmera desce das estrelas; uma luz se acende longe. "Tironi Tech apresenta" |
| 3,4 | A | Caverna: o viajante de capuz passa e os cristais respondem à lanterna |
| 6,9 | A | De costas para o vale, antes do amanhecer. Uma rajada levanta a capa e o capim |

## Vida (10,3 – 26,0 s · "trilha")
| Tempo | | Plano |
|---|---|---|
| 10,3 | A | O sol nasce no primeiro tempo da música; pássaros, cervo, coelhos |
| 14,2 | J | O vale do alto, descendo até a vila |
| 18,2 | J | Um morador pescando na margem. **Eles sentem.** |
| 20,1 | J | Corte de árvore |
| 22,1 | J | O painel de memórias de um morador. **Eles lembram.** |

## Perigo (26,0 – 38,7 s · "boss_lobo")
| Tempo | | Plano |
|---|---|---|
| 26,0 | A | Olhos se abrem no escuro; o lobo sai da mata |
| 29,2 | J | Moradores e o lobo, à noite |
| 30,8 | J | Chuva sobre a vila. **Eles têm medo.** |
| 32,3 | A | Lanterna contra lobo: ameaça, recuo, salto, golpe |
| 35,5 | J | Caça com arco |
| 37,1 | J | Mineração na caverna |

## Comunidade e clímax (38,7 – 63,5 s · "menu")
| Tempo | | Plano |
|---|---|---|
| 38,7 | A | A fogueira; dois chegam e sentam, ideias viram balões |
| 42,8 | J | Uma conversa de verdade, com recusa. **E você… só sussurra.** |
| 46,9 | J | Construção. **Eles decidem.** |
| 49,0 | A | A vila cresce a cada batida, atravessando um dia inteiro |
| 53,1 | J | Meio compasso cada: fogo, abrigo, arco, picareta |
| 57,3 | J | Um tempo cada: bancada, plantio, serra, lobo |
| 59,4 | J | Recuo até o vale inteiro |
| 61,4 | A | Todos correm para a luz |

## Respiro e título (63,5 – 75,0 s)
| Tempo | | Plano |
|---|---|---|
| 63,5 | A | O mesmo penhasco do começo, agora ao pôr do sol e acompanhado |
| 67,6 | A | **NEXORIA** nasce atrás das serras |
| 69,5 | A | "Um jogo de Tironi Tech" |

## Regravar
`python tools/trailer/trailer.py` regrava tudo com o cliente atual do repositório e remonta, a partir dos
pacotes em `trabalho/pacotes`. Sem eles (ou para usar outro servidor), rode antes com `--capturar`: joga o mundo de novo, uns 50 min.
Os segundos dos recortes em `roteiro.py` valem para a captura original; depois de uma captura nova, confira a folha de contato.
`--so jogo` refaz só a gameplay, `--trilha musica.wav` troca a música. Vídeos e intermediários ficam fora do git.

A trilha atual foi exportada no FL Studio Trial, cuja licença não permite uso comercial: para divulgar, use a versão sem música ou troque a faixa.
Os efeitos são sintetizados em `som.py`, sem amostras de terceiros.
