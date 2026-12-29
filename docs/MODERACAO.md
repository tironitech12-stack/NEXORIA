# Moderação (para quem cuida do servidor)

Os comandos rodam na própria máquina do servidor e usam o mesmo banco do jogo (`NEXORIA_DB`). Não há senha nem chave: só quem tem acesso à máquina consegue usá-los.

```
world-server --abusos                 # últimos 200 registros e bloqueios ativos
world-server --banir NomeDoPersonagem # bloqueia as contas registradas com esse nome
world-server --banir conta:0123abcd…  # bloqueia uma conta (identificador que aparece em --abusos)
world-server --banir ip:203.0.113.7   # bloqueia um endereço (afeta quem divide a mesma rede)
world-server --desbanir conta:0123abcd…
```

No Fly: `fly ssh console -C "/app/world-server --abusos"`.

O servidor relê os bloqueios a cada 10 segundos. O identificador da conta são os 16 primeiros caracteres da chave local do jogador; a chave inteira nunca é registrada.

## Cópias da partida

A partida fica na tabela `saves`; a cada 10 minutos uma cópia vai para `backups` (as 6 mais novas ficam). Se a partida atual não abrir, o servidor usa a última cópia boa e guarda a inválida em `corrupted`. Se nada abrir, ele não inicia e não sobrescreve o banco. As cópias estão no mesmo arquivo: mantenha também os instantâneos do volume da hospedagem.

## Limites ajustáveis

| Variável | Padrão | O que limita |
|---|---|---|
| `NEXORIA_MAX_PLAYERS` | 64 | partidas abertas no servidor |
| `NEXORIA_MAX_PLAYERS_PER_IP` | 6 | partidas abertas por endereço |
| `NEXORIA_AI_DAILY_CALLS` | 600 | chamadas pagas de IA por dia |

Sem visitantes há 5 minutos, o servidor público pausa a IA paga do vale. Vale também definir um teto de gasto na conta do provedor de IA.
