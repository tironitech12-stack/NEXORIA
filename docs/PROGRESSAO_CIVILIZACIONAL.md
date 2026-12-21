# NEXORIA | Progressão das seis eras

Análise do servidor local em 21/12/2026. O plano abaixo é uma proposta de design. Os valores das receitas existentes vêm do código. Os critérios futuros são metas de teste ajustáveis.

## O que já existe

A escala atual mede projetos de uma pessoa. Em sim/projects.rs, stage() conta os terrenos construídos e grow() propõe o seguinte após assoalho, picareta, lança e arco. A fornalha é um ramo paralelo. É possível terminar a sequência de edifícios sem ter de alimentar uma aldeia, cultivar, vender ou governar.

| Ordem | Obra | Consumo direto |
|---|---|---|
| 1 | Casa de madeira | 20 tábuas, 8 toras, 10 fibras |
| 2 | Bancada | 6 tábuas, 2 cabos |
| 3 | Depósito | 12 tábuas, 6 toras |
| 4 | Serraria manual | 20 tábuas, 10 toras |
| 5 | Loja de madeira | 30 tábuas, 12 toras, 8 fibras |

Total de 88 tábuas, 36 toras, 18 fibras e 2 cabos. Produzir tudo do zero para essas obras exige 30 toras para 90 tábuas, usando uma tábua para os dois cabos. São 66 toras no total, com uma tábua de sobra, fora abrigo, ferramentas, assoalho, combustível e estoque comercial. A serraria reduz o tempo-base de desdobro de 12 para 5 ciclos na rotina de obras.

### Cadeias verificadas no código

- Madeira com machado → 2 toras e 1 lenha por coleta. 1 tora → 3 tábuas e 1 lasca. 1 tábua com faca → 2 cabos.
- Caça bem-sucedida → 2 carnes, 1 couro e 1 osso. 1 osso + 1 fibra → agulha. Com agulha e 3 couros, o habitante faz roupa em casa.
- Fogueira com 3 pedras. Para acender, 2 lenhas e 1 lasca. Fornalha com 6 pedras e 2 lenhas. Com a fornalha acesa, 2 minérios + 1 lenha → 1 metal. Metal + cabo → martelo. Com martelo, outro metal permite cunhar 4 moedas ou melhorar a picareta existente.
- 1 fruta plantada → maturação em 260 ciclos → 3 frutas na coleta. O ganho líquido potencial é de 2. Amadurecer não garante colheita. O planejador tenta obras, compras e caverna antes desse plantio. Após o primeiro cultivo, repetir depende do objetivo pessoal.
- O comércio da loja gira em torno de tábuas. O estoque comercial, a cotação e a compra já existem. A reserva coletiva para atravessar períodos de escassez ainda precisa ser criada.

## Sequência recomendada de entregas

1. **Medição.** Registrar por habitante e povoado o tempo até cada marco, último progresso, insumo em falta, área livre, causa de morte e saldo de comida. Separar maturação de colheita e oferta de venda concluída. Rodar várias sementes em modo solo e coletivo.
2. **Base de produção.** Migrar primeiro tora → tábua e minério → metal para um catálogo com entradas, saídas, subprodutos, ferramenta, estação, combustível, duração e conhecimento. A IA deve conseguir planejar de trás para frente. Reservar entradas, revalidar na conclusão e liberar em interrupções. Testar falta de insumo, dois agentes disputando o mesmo item e retomada do save.
3. **Sobrevivência sustentável.** Medir esgotamento de madeira, fibra, alimento e fauna. Implementar regeneração limitada, replantio, reprodução animal e conservação de alimentos. Manter jazidas finitas com prospecção, reciclagem e novas regiões. Validar dez dias sem reposição artificial.
4. **Agricultura.** Dar prioridade à comida quando houver risco de fome. Criar sementes reservadas, canteiros, água para irrigação, enxada e celeiro. Trigo → farinha no moinho → pão no forno. Adicionar curral, alimentação, reprodução e produção animal. Testar três safras seguidas sem consumir a última semente.
5. **Aldeia.** Criar entidade persistente com membros, território, estoque, funções, pedidos e técnicas aprendidas. Permitir formação no solo com novos moradores ou migração. Garantir que o agricultor abasteça o ferreiro e receba ferramenta. Testar a saída do fundador e a continuidade das tarefas.
6. **Medieval.** Diferenciar ferro, cobre, carvão e argila. Madeira → carvão vegetal. Minério de ferro + carvão → ferro. Ferro + cabo → enxada. Argila + calor → tijolo. Criar estradas, carroças, mercado de vários bens, conselho, tributos e obras públicas. Demonstrar duas aldeias suprindo necessidades diferentes e financiando uma ponte que muda rotas.
7. **Industrial.** Adicionar aço, engrenagens, caldeira, motor, gerador, fios e rede elétrica. Medir potência, combustível, manutenção e transporte. Uma serraria motorizada deve superar a manual em produção por trabalhador e parar quando faltar energia.
8. **Tecnológica.** Criar laboratórios, ensino, vidro, silício purificado, circuitos, sensores, baterias e medicamentos. Exigir energia e insumos de fabricação. Demonstrar irrigação automática e redução de mortes por infecção com tratamento disponível.
9. **Espacial.** Criar alumínio, ligas, propelente, navegação, plataforma, carga e suporte de vida. Simular órbita e regiões independentes. Testar lançamento com desconto de carga, pouso e colônia que produza água, oxigênio, alimento e energia entre duas entregas.

## Como reconhecer uma era

Separar domínio individual, capacidade do povoado e conhecimento histórico. Mostrar no painel Ciência o que já funciona, o que falta e quem pode contribuir. Uma descoberta pode ser preservada mesmo se a produção parar. Uma cidade sem energia mantém o conhecimento elétrico e perde temporariamente a capacidade de operar máquinas.

Para o primeiro marco coletivo, propor três moradores, três colheitas consecutivas, reserva para dois dias calculada pelo consumo real e uma ferramenta produzida por um morador e utilizada por outro. Validar depois de salvar e reiniciar. Para partidas solo, disponibilizar moradores antes de exigir esse marco.

## Referências no servidor

- sim.rs — seleção de tarefas, maturação e prioridades.
- sim/actions.rs — consumo e entrega de materiais.
- sim/projects.rs — PLANS, grow, craft_work, plan_work, finish_site e sale.
- sim/economy.rs — preço, orçamento e trocas.
- sim/cave.rs — jazidas e esgotamento.

## Amostra de execução

Teste temporário em cópia do servidor, com Land::new(seed, false), Ana, perfil 0, aparência 0, sem comandos ou itens injetados. Resultados parciais, sem validação de uma aldeia.

| Semente | Ciclos | Obras concluídas | Cultivo amadurecido | Fornalha, cunhagem e picareta de metal |
|---|---|---|---|---|
| 518 | 5.000 | 5, até loja | Sim | Sim |
| 518 | 30.000 | 5, até loja | Sim | Sim |
| 519 | 5.000 | 2, depósito em construção | Não | Sim |

O habitante estava vivo nas três observações. A amostra demonstra que a metalurgia pode preceder o primeiro cultivo e que a loja é alcançável. Não mede venda, colheitas repetidas, probabilidade de sucesso ou estabilidade populacional. O ensaio foi interrompido após esses pontos.
