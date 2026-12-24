# Moradias: da cabana ao prédio alto

Regras em `apps/world-server/src/sim/housing.rs`, desenho em `apps/client-godot/homes.gd`, figuras geradas por `scripts/moradias_art.gd`.

| Bloco | Moradia | Era | Obra exigida | Materiais da oficina do vale | Moedas | Vagas | Descanso (ciclos) |
|---|---|---|---|---|---|---|---|
| 6 | Cabana | Primitiva | nenhuma | 2 toras, 1 fibra (do morador) | 0 | 1 | 12, ou 9 com assoalho |
| 9 | Casa de madeira | Agrícola | Celeiro | 8 tábuas, 2 fibras, 2 pedras | 0 | 1 | 8 |
| 26 | Casa de tijolo | Medieval | Forno | 10 tijolos, 4 tábuas | 0 | 1 | 7 |
| 27 | Casa moderna | Industrial | Gerador | 8 tijolos, 4 vidros, 2 aços, 2 fios, 2 energias | 1 | 2 | 6 |
| 28 | Prédio baixo | Tecnológica | Fábrica | 14 tijolos, 6 vidros, 4 aços, 4 fios, 4 energias | 2 | 4 | 6 |
| 29 | Prédio alto | Tecnológica | Plataforma | 12 tijolos, 10 vidros, 8 aços, 3 ligas, 2 circuitos, 6 energias | 4 | 8 | 5 |

- A pessoa decide por ambição, gosto (prompt) e moedas. Quem fala em vida simples não troca de casa. O jogador pode sugerir "casa moderna", "prédio" ou "vida simples" na conversa.
- Uma encomenda por vez: a oficina produz o que falta, o morador leva ao lote e constrói. Se morrer ou desistir, os materiais voltam. Depois de cada casa, a oficina volta às obras do vale por um tempo.
- De tijolo para cima, a casa aquece o corpo mais depressa e o descanso cura um pouco mais.
- Lote: o próprio lugar ou outro a até 14 blocos. Prefere terreno limpo; senão, o dono tira até 8 árvores, moitas ou pedras, que vão para a oficina. Água, casas, obras, marcos e canteiros nunca são cobertos. Sem lote, a casa não cresce.
- Vagas de casas modernas e prédios são alugadas por 1 moeda a conhecidos que vivem em cabana ou sem casa.

## Cenários de teste

`NEXORIA_TEST=1 NEXORIA_VALE=<fase>` monta o vale (partida local e demonstração) nos mesmos lotes em todas as fases:
`cabana`, `madeira`, `tijolo`, `moderna`, `predio`, `torre` e `rua` (todos os níveis lado a lado).
Com `+obra` (ex.: `torre+obra`), a primeira casa começa um nível abaixo e o dono a ergue com andaime.
Use sempre `NEXORIA_DB` com um arquivo descartável: o cenário substitui o vale daquele save.
