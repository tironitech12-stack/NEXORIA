# Física e vida do ambiente

O cenário reage ao que o servidor manda. Tudo aqui é visual e roda no cliente: nenhum bloco,
recurso ou habitante muda por causa destes efeitos.

## O que foi estudado

Princípios de Terraria e Minecraft, sem copiar arte, sons, nomes ou código.

| Princípio | Fonte | Como aparece no vale |
|---|---|---|
| O vento persegue um alvo que muda aos poucos, com rajadas fortes de vez em quando; copas, capim, folhas e chuva reagem | [Wind](https://terraria.wiki.gg/wiki/Wind), [Windy Day](https://terraria.wiki.gg/wiki/Windy_Day) | Um só vento move capim, folhas, fumaça, brasas e areia |
| A qualidade da água tem níveis: só movimento próprio ou também ondas de quem passa | [Settings](https://terraria.wiki.gg/wiki/Settings) | Espuma sempre; anéis de passos, jangada, folhas e chuva conforme a qualidade |
| Quedas-d'água e goteiras são só visuais, sem gastar o líquido | [Liquids](https://terraria.wiki.gg/wiki/Liquids) | Respingo nas cachoeiras e goteira na caverna |
| Mexer numa árvore solta um punhado de folhas | [Trees](https://terraria.wiki.gg/wiki/Trees) | Folhas caem no vento, na batida, na queda e na muda nova |
| O bloco quebrado solta pedaços com a própria textura; a folha usa a cor da copa | [Particles](https://minecraft.wiki/w/Particles_(Java_Edition)) | Lascas e folhas com cores tiradas da figura |
| O item no chão balança só na imagem e sobe na água | [Item](https://minecraft.wiki/w/Item_(entity)) | Toras quicam, assentam e vão até quem cortou; folha boia |
| A chuva respinga onde bate e a copa pinga | [Rain](https://minecraft.wiki/w/Rain) | Respingos, poças que crescem e secam, copa pingando depois |
| Areia sem apoio cai; fogo se espalha por vizinhança e a chuva apaga | [Falling Block](https://minecraft.wiki/w/Falling_Block), [Fire](https://minecraft.wiki/w/Fire) | Só proposta, abaixo |

As wikis não descrevem como a árvore tomba nem como o capim cede a quem passa. Essas duas
partes são desenho nosso: pêndulo invertido e mola amortecida.

## O que entrou

- **Acontecimentos reais**, lidos do remendo do servidor: árvore cortada tomba, quica, levanta
  poeira e folhas e solta duas toras; pedra, minério e jazida lascam; construção pronta levanta
  poeira; planta colhida e muda nova soltam folhas. No primeiro estado ou numa reconexão nada
  é encenado.
- **Quem anda**: capim se dobra e volta, pegadas na areia e no chão molhado, anéis e respingos na
  beira, esteira da jangada, reflexo na água, pó na caverna.
- **Tempo**: poças e respingos enquanto chove, bruma no fim da noite e depois da chuva, vagalumes
  à noite sem chuva, brasas, fumaça e luz oscilante em fogo aceso.
- **Lugar**: espuma nas margens, folhas no vento, areia na rajada, ciscos e goteiras na caverna.

O vento não vem do servidor: é enfeite e não deve ser usado como informação do mundo. O servidor
também não manda estação do ano, então nada muda por estação.

## Como funciona

| Arquivo | Papel |
|---|---|
| `ambient.gd` | Eventos, vento, água, quedas e desenho |
| `ambient_bits.gd` | Até 300 partículas num pool fixo e em duas chamadas de desenho |
| `ambient_grass.gd` / `.gdshader` | Capim por pedaço de 16×16; vento na placa de vídeo, molas só nos tufos pisados |
| `ambient_art.gd` | Texturas pequenas geradas por código |
| `test_ambient.gd` | Teste sem servidor: `--headless --script res://test_ambient.gd` imprime `AMBIENT OK` |

`main.gd` chama `setup`, `state_changed(antes, remendo, agora)`, `tick(delta, área)`,
`draw_ground`, `draw_over` e `draw_glow`; as linhas têm a marca `AMBIENTE`. Árvores e cachoeiras
vêm dos objetos de `land.gd`. O resto do pedaço é lido uma vez, em fatias de até 0,7 ms.

Arrasto e molas usam a solução exponencial exata; a queda da árvore usa passos fixos de 4 ms.
A física anda no máximo a 60 vezes por segundo; acima de 110 partículas, metade anda por vez.
**Reduzir animações** desliga partículas, vento, espuma e molas. **Qualidade** reduz capim,
partículas e bruma, e a baixa tira o reflexo das árvores.

## Exigiria mudar o servidor (proposta)

1. **Areia que cai.** O mapa é visto de cima e não guarda altura. Seria preciso altura por bloco e
   uma lista de blocos a revisar quando um vizinho muda, em vez de varrer o mapa a cada passo.
2. **Água que escorre.** Nível de 0 a 7 por bloco e fila de blocos ativos com limite por passo,
   para um canal cavado encher. Mexe em caminho, jangada, pesca e gravação.
3. **Fogo que se alastra.** Combustível e idade por bloco, sorteio pela semente do mundo, chuva
   apagando. Precisa de regras para casas e pessoas antes de ser ligado.
4. **Vento e estação no estado.** Um valor de vento serviria ao moinho e ao cliente ao mesmo tempo;
   a estação permitiria copa e folhas de outra cor.
