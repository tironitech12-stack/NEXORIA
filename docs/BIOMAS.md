# Biomas, flora e bichos pequenos

Tudo aqui é enfeite do cliente. O servidor não sabe que existe: nenhum bloco, recurso, caminho ou save muda.

## Biomas

O bioma sai da posição do bloco e dos vizinhos (água, areia, serra, caverna), mais ruído de semente fixa.
É igual para todos os jogadores e entre sessões. A mata segue as mesmas ondas com que o servidor plantou as árvores.

| Bioma | Onde | Flora | Bichos |
|---|---|---|---|
| Campina | Clareiras comuns | Trevo, margarida, miosótis, uma roseira ou girassol | Passarinho, borboleta, grilo |
| Beira de rio | Até uns 4 blocos da água doce | Taboa, junco-do-brejo, copo-de-leite, miosótis, vitória-régia no remanso | Sapo, libélula, peixe |
| Campo florido | Clareiras em manchas | Margarida, papoula, lavanda, tulipa, roseira (vermelha, rosa, branca), girassol | Abelha, borboleta, passarinho |
| Mata fechada | Onde há mais árvores | Samambaia, bromélia, cogumelo, musgo, folhas secas, tronco caído, toco | Grilo |
| Bosque de pinheiros | Mais comum ao norte | Agulhas e pinhas, cogumelo, samambaia, toco | Passarinho |
| Encosta pedregosa | Pé da serra | Líquen, musgo, lavanda, pedra com limo, cipó na rocha | Lagartixa |
| Praia e restinga | Areia e entorno | Capim-da-praia, ipomeia-da-praia, alga, estrela-do-mar | Caranguejo |
| Boca de caverna | Em volta das grutas | Musgo, samambaia, ipomeia, pedra com limo | Morcego |
| Cerrado | Mais comum ao sul | Capim-dourado, mandacaru, coroa-de-frade, bromélia | Passarinho, grilo |

As árvores que dão tora continuam nos mesmos blocos. Só a figura acompanha o lugar: pinheiro no pinhal,
copa larga na mata, ipê amarelo ou rosa no campo e no cerrado.

## Como o cenário participa

- Flores e capim se abrem para quem passa. O vento é o do `ambient.gd`.
- Flores fecham no escuro e na chuva forte. Mandacaru e coroa-de-frade fazem o contrário.
- Estações de 15 dias do jogo mudam o que está em flor. É conta do cliente sobre o `tick`: o servidor não tem estação.
- Sapo mergulha, passarinho voa, caranguejo se enterra e peixe foge. Borboleta e peixe se aproximam de quem fica parado.
- Sapos cantam no escuro e na chuva. Morcegos e grilos saem no escuro. Os vagalumes são do `ambient.gd`.
- Parar o mouse mostra nome e uma frase. O clique não é interceptado.

Para não confundir com recurso: a roseira é aberta e mostra os galhos, a pedra com limo é baixa e verde,
e nada decorativo tem os três cubos coloridos das jazidas.

## Arquivos

| Arquivo | Papel |
|---|---|
| `biomes.gd`, `biomes.gdshader` | Bioma, tom do chão, plantio por pedaço de 16×16, reação na placa de vídeo |
| `critters.gd` | Bichos na tela (até 44, menos na qualidade baixa) e sons |
| `scripts/bioma_art.gd` | Gera `art/bioma/*.png` |
| `tools/music/bioma_sfx.py` | Gera `audio/sfx/bioma_*.wav` |

**Reduzir animações** para vento, reação e voo. **Qualidade** reduz plantas e bichos. Abaixo de 0,9 de zoom não há bichos.

## Para virar simulação (proposta)

1. **Colher flores.** Bloco próprio por flor, gravado no mapa, com ação de colher, item e tempo de rebrota. O bioma teria de ser calculado no servidor.
2. **Pescar estes peixes.** Hoje `fish` é um sorteio. Precisaria de cardume por trecho de rio, com posição e quantidade no estado.
3. **Abelhas e mel.** Ligar a jazida Colmeia ao número de flores em volta.
4. **Sapos e insetos.** População por brejo, com efeito na lavoura.
5. **Estação do ano.** Um campo no estado, para cliente, plantio e clima usarem o mesmo calendário.
