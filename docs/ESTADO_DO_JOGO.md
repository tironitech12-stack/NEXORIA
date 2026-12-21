# Terra Viva • revisão dos quatro anexos

## O que mudou

Na criação, abra **Atributos e objetivos**. O servidor aceita até 30 pontos, com limite de cinco por atributo. Um personagem já existente recebe valores médios quando o save é migrado. A migração mantém o inventário, o histórico e o terreno. Os valores de criação são imutáveis durante a vida. O prompt continua editável.

| Grupo | Funcionamento desta versão | Limites |
|---|---|---|
| Genética e corpo | Altura, metabolismo, imunidade e longevidade derivados do nome e nascimento. O metabolismo altera a fome. Um ano equivale a 365 dias de 1.440 ciclos. | Altura descritiva, sem hereditariedade, infância ou descendência. |
| Fisiologia | Fome, sede, energia, sono, digestão, excreção, higiene e temperatura. Descanso, lavagem junto ao rio e saneamento levam tempo. | Sem dieta balanceada ou saneamento coletivo. |
| Saúde | Mordidas ferem, provocam dor e podem infeccionar. Recuperação de ferida depende de tempo, imunidade e higiene. Não restitui pontos de vida. | Infecção grave ainda é fatal. Sem tratamentos ou medicina. |
| Capacidades | Força reduz tempo de coleta e construção, resistência reduz fadiga e destreza acelera fabricação. | Equilíbrio, agilidade e mobilidade por membro pendentes. |
| Cognição | Inteligência afeta duração de testes, criatividade afeta amarras, atenção aumenta alcance e memória amplia histórico espacial recente. O vale é dividido em células a1–h8. A primeira passagem registra a célula e o que há nela. A exploração prefere células pouco visitadas. As fontes de recurso precisam ser observadas. | Navegação conhece obstáculos. A câmera mostra toda a região. O rio continua intransitável. |
| Evolução | Depois das ferramentas, o habitante acende fogueira, constrói casa, bancada, depósito, serraria e loja. Lenha, lasca, couro, osso e minério entram nesses projetos. | Couro e osso não tinham uso. A casa exige estoque real de tábuas, toras e fibras. |
| Personalidade e emoções | Ambição, coragem, empatia, sociabilidade e agressividade influenciam prioridades, medo ou ensino. Medo, alegria, frustração, confiança e estresse mudam com os eventos. | Sem culpa, tristeza, raiva ou personalidade evolutiva completa. |
| Valores | Segurança, liberdade, riqueza e solidariedade alteram pontuações de exploração, mineração ou interação. A crença escrita fica no histórico pessoal e pode ser perguntada em conversa. | Texto de crença é descritivo. Sem instituições ou religião organizada. |
| Habilidades e experiências | Prática bem-sucedida por atividade, coleta mais rápida com repetição, ensino de amarras por proximidade e memória de até 48 marcos com local e horário. | O aprendiz ainda testa com insumos. Sem ensino de todas as técnicas, carreira formal ou expedições. |
| Sociedade | Encontros, trocas, parceiros e partilha de alimento. A demo contém 12 habitantes. Moedas nascem na fornalha: com martelo e fogo aceso, 1 metal vira 4 moedas. Na loja, o dono pensa no preço da tábua e o comprador avalia se o saldo cobre a oferta. | Não surgem NPCs humanos no mundo pessoal. Faltam comunidades, reputação coletiva, contratos, contrapropostas e governo. |
| Ambiente | Chuva, variação de temperatura, terreno persistente, fauna e cultivo com consumo de fruta, amadurecimento e colheita. | Uma região de 64 × 64. Faltam relevo regional, subsolo, estações, várias espécies com ecologia completa e regeneração natural. |
| Continuidade | Servidor independente opcional. Um dia leva cerca de 9 min 36 s. O mesmo tempo passa com ou sem cliente. Sem invulnerabilidade. | Exige computador e servidor ligados. Sem nuvem ou simulação retroativa. |

## Arquitetura e ordem de execução

O diretório apps/world-server/src/sim separa navegação, decisões e percepção, fisiologia e memória, execução de ações, conversa e economia. O módulo sim.rs coordena a região, fauna, planejamento e atividade. A cada passo, a região atualiza animais e cultivos, registra observações e avalia fisiologia, morte e perigo antes de continuar o trabalho. A execução valida materiais ao concluir, registra experiência e permite contato social. A prática não desbloqueia tecnologia global. A interface recebe o motivo da atividade. A aba Pessoa reúne estado, traços e valores. Ciência reúne prática e aprendizado. Diário → Memórias conserva marcos relevantes.

O servidor ainda usa recursos Bevy por mundo, WebSocket com snapshots completos e SQLite síncrono. Não há Tokio, REST, assinaturas regionais, deltas, histórico ilimitado, armazenamento distribuído, particionamento espacial completo ou produção multiusuário segura. Permanecem pendentes uma simulação de materiais orientada por dados, cadeias industriais e experimentação aberta. As animações usam sprites e efeitos em tempo real, com limitações de direção e variedade. O adaptador online segue opcional. No modo contínuo ele deixa de agendar novas consultas após dois segundos sem contato do cliente proprietário. Uma chamada iniciada pode terminar.

## Evidências no Windows

- cargo fmt, check, clippy e 22 testes Rust passaram. Testes incluem migração, rejeição de orçamento excedido, alteração da prática, colheita, ensino, morte, interrupção por perigo e escambo.
- O fluxo Godot em test_flow.gd validou criação, redistribuição dos pontos, objetivo, personalidade, conversa, navegação, memórias e retomada. Capturas reais em atributos.png, criacao.png e jogo.png.
- scripts/continuity.py inicia um banco temporário e servidor de teste na porta 17343. Ao fechar o cliente, o ciclo avançou de 12 a 17. Com o processo parado o banco permaneceu igual. Após reiniciar, chegou ao ciclo 19 sem duplicar a conversa. Configure GODOT e execute python scripts/continuity.py com o servidor compilado.
- Benchmark em debug, 2.000 ciclos e 12 habitantes, 7,90 s e 12 abrigos. Apenas simulação, sem rede e disco. Não validado com 100, 1.000 ou 10.000 habitantes. O fluxo de continuidade foi testado por segundos, sem ensaio de uma noite inteira.
- O modo local e a demo foram validados. Não houve nova chamada paga, teste de conexão online ou validação em Linux nesta revisão.
