# Terra Viva · NEXORIA

[Atributos, motores, testes e limitações atuais](docs/ESTADO_DO_JOGO.md)

[Regras do vale](docs/REGRAS.md) (no servidor: `/regras`) · [Moderação](docs/MODERACAO.md) · [Privacidade (rascunho)](docs/PRIVACIDADE.md)

**Modo contínuo no Windows** — feche a partida anterior antes de abrir Mundo continuo.cmd. Mantenha a janela do servidor aberta. Feche o Godot e volte por Jogar.cmd. Pressione Enter na janela do servidor para parar. O jogo grava em SQLite a cada ciclo. Se deixar o mundo ativo, seu personagem pode morrer. Não há avanço com o computador desligado ou suspenso. O modo local comum encerra o servidor quando o cliente original é fechado.

Na criação, abra Atributos e objetivos. Depois, veja Pessoa, Ciência e Diário → Memórias. Pergunte sobre saúde, objetivos, recursos, crenças ou lembranças.

Protótipo em português, agora também no navegador e no celular. No Windows preparado, abra **Jogar.cmd** para o modo desktop ou **Jogar web.cmd** para o modo web. Mantenha a janela do lançador aberta. O servidor encerra quando o jogo fecha. Abra Criar habitante, digite o nome e escolha aparência e perfil. Na demo, use as setas no topo para alternar entre 12 habitantes. Os dois mundos têm estados separados.

Arraste o mapa com o botão esquerdo, use a roda para aproximar, Seguir para centralizar e F11 para tela cheia. Na conversa experimente “Como está?”, “Por que você está fazendo isso?”, “Onde tem água?”, “O que você precisa?” ou “Quem é você?”. A IA local lê o estado real do habitante, a personalidade, o mapa conhecido e o turno anterior. Um conselho de água pode mudar a prioridade temporária. Nenhuma mensagem concede itens ou técnicas.

![Captura da demo](docs/jogo.png)

## Instalação e execução

- Cliente Godot 4.8 padrão. Defina GODOT com o caminho do executável caso ele não esteja no PATH ou em Downloads no Windows.
- Para recompilar, instale Rust estável com Cargo e compilador C compatível. Testado com Rust 1.100.1 GNU e MinGW-w64 no Windows. Confirme com `cargo --version`, `rustc --version` e `godot4 --version`. O build inicial baixa crates. A execução local dispensa rede externa e chaves.
- Windows com PowerShell — `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Build`. Nesta máquina o script também reconhece a instalação isolada em D:\NexoriaBuild. O binário terra-viva-server.exe é ignorado pelo Git e reconstruído quando ausente.
- Linux — instale o compilador C da distribuição, Rust e Godot. Rode `sh scripts/dev.sh`. Linux ainda não foi validado.
- Servidor independente — `cargo run --locked`. Em outro terminal, `godot4 --path apps/client-godot`. Para importar um checkout novo, antes rode `godot4 --headless --path apps/client-godot --import`. Nesse modo o mundo continua sem cliente até interromper o servidor. Evite dois servidores na porta 17342.
- Dados — O servidor prioriza NEXORIA_DB, depois o caminho de save-path.local e por último terra.sqlite na raiz. Nesta instalação, o banco ativo está em D:/NEXORIA-Saves/terra.sqlite. O arquivo na raiz ficou como backup. Com save-path.local presente o servidor exige que o banco exista. Falhas de escrita pausam a simulação, com nova tentativa a cada três segundos. A identidade local fica em user://local.key, normalmente %APPDATA%\Godot\app_userdata\Terra Viva no Windows. Preserve a chave e o banco juntos. Há uma vida ativa por chave no mundo normal. Depois da morte, Nova vida cria outra pessoa.
- **Reiniciar os dois mundos de desenvolvimento** — com o servidor parado, mova o banco e eventuais arquivos auxiliares para uma pasta de backup. A próxima execução começa do zero. O tempo parado não conta.

## Web, celular e o mesmo vale

- No Windows, **Jogar web.cmd** recompila o servidor, exporta o cliente Godot para `web/` e abre `http://127.0.0.1:17342`.
- Para liberar o acesso na rede de confiança, execute `powershell -ExecutionPolicy Bypass -File scripts/web.ps1 -Lan`. No celular, abra `http://IP-DO-COMPUTADOR:17342`. Gire a tela. Arraste o mapa com o dedo e use `+` / `−` para o zoom.
- Todos entram no mesmo mundo, até 24 habitantes. Não há salas nem código de convite. Cada chave cria o próprio personagem nesse vale.
- O vale é dividido em setores a1–h8. Veja o setor atual no topo, a lista em Relações e os nomes no Mapa. Peça “Vá até Lia” ou “Vá para c3”, ou use **Ir até** em Relações. O personagem só interage de perto: conversa, ensino e troca acontecem quando os dois estão no mesmo trecho.
- O mundo continua enquanto o servidor estiver ligado. Publique o servidor em Fly.io, Railway ou Render com disco persistente. O `Dockerfile` e o `fly.toml` sobem o processo e o cliente web juntos. O Vercel pode hospedar só os arquivos de `web/`, desde que o cliente aponte para o servidor com `window.NEXORIA_WS = "wss://seu-servidor"` em `web/config.js` antes da publicação. Em hospedagem conjunta, deixe o valor vazio. Use uma única instância com volume em `/data`. Em http://127.0.0.1:17342, abra Modelo e personalidade, informe a chave da sessão e clique em Consultar modelos. Escolha um modelo e clique em Aplicar. A conexão dura até o servidor ser encerrado. No Fly.io, configure os segredos OPENAI_API_KEY e NEXORIA_AI_CODE (um código privado aleatório de pelo menos 24 caracteres) antes de publicar a nova imagem. Em HTTPS, abra Modelo e personalidade, informe o código, clique em Desbloquear, escolha um GPT e aplique. Quem tiver o código consome créditos da conta; o servidor aceita até dois perfis por execução e reiniciar revoga os acessos. Sem o código configurado, visitantes usam só a IA local. Para abrir o GPT a qualquer visitante, sabendo que a conta paga por todos, defina NEXORIA_AI_OPEN=1. O modelo do vale (NEXORIA_WORLD_MODEL) usa a chave mesmo sem visitantes. Pode trocar o modelo quando quiser.
- **Jev (TypeSafe):** defina `TYPESAFE_API_KEY` no computador ou no servidor (nunca no Git), reinicie e escolha `jev-1.16.0` em Modelo e personalidade. O Jev só escolhe entre opções: decide o próximo passo do habitante, e as conversas continuam na IA local. O estado do habitante, incluindo seus conselhos recentes, é enviado a api.typesafe.ai. No servidor público vale a mesma regra de código privado do GPT. Todos os habitantes pensam e agem com um modelo. Sem configuração, a IA local continua disponível. Após mudar o cliente, exporte novamente o preset Web e inclua todos os arquivos index.* no Git.
- HTTPS exige `wss://`. Saúde do processo: `GET /health`.

## Validação

Execute `cargo fmt --check`, `cargo check --locked`, `cargo test --locked`, `cargo clippy --all-targets --locked` e `cargo run --locked -- --bench`. No Windows o ambiente GNU específico desta máquina está configurado no bloco de build do script. Para reproduzir a captura use `powershell -ExecutionPolicy Bypass -File scripts/dev.ps1 -Smoke` com o servidor parado. Para o fluxo automatizado use um servidor com NEXORIA_DB apontando para um arquivo novo e execute `godot4 --headless --path apps/client-godot --script res://test_flow.gd --quit-after 900`. Confira FLOW OK.

Arte original gerada por scripts/art.py com Python e Pillow. Os PNGs prontos estão no projeto. As referências visuais serviram de orientação. Veja [arquitetura e limites](docs/VALIDACAO.md).
## Atualização de exploração e IA

Jogar.cmd inicia em IA local. Sem modelo externo, cada habitante escolhe o próximo passo pela personalidade, pelos gostos, pelas habilidades e pelo que já viveu. Pode construir, minerar, caçar, pescar, explorar, descansar ou ficar quieto. Não há próxima obra obrigatória. Para usar um modelo de verdade sem custo, instale o Ollama em https://ollama.com, baixe um modelo com `ollama pull llama3.2` e deixe o Ollama aberto. O jogo lista esses modelos em Modelo e personalidade, sem chave e sem cobrança. Na criação, use IA local / Escolher GPT e Consultar modelos. A chave digitada da OpenAI passa pelo WebSocket local de loopback e permanece em memória durante a sessão. Na aba Pessoa, use Editar IA e personalidade. O prompt de até 1.500 caracteres é salvo no banco local. Jogar com OpenAI.cmd aceita OPENAI_API_KEY do ambiente ou solicita entrada oculta para a sessão. Requer Python 3 e a identidade criada pelo lançamento local. Consulte a lista em Decisões durante a criação ou em Pessoa durante a partida. O seletor lista todos os IDs devolvidos pela conta, com busca. A disponibilidade na lista não garante compatibilidade com Responses ou saldo. Volte a IA local para interromper novas sugestões. A seleção do modelo persiste, a chave digitada não é gravada pelo jogo.

No modo online, o servidor pode consultar o modelo uma vez a cada dois minutos reais enquanto estiver rodando, inclusive no menu. Pode haver cobrança. Envia o prompt de personalidade, perfil, traços, necessidades e inventário. A IA local interpreta a pergunta, o estado do corpo, o inventário, o mapa, as memórias e o prompt, inclusive termos como explorar, cauteloso, mineração, vegetariano e não caçar. Ao conversar com um modelo conectado, cada envio pode gerar uma chamada adicional com nome, mensagem, dois turnos anteriores, prompt, eventos recentes e estado do personagem. O texto de resposta não altera o mundo. A origem aparece no chat e erros mantêm a resposta local. O modelo sugere uma prioridade entre explorar, coletar madeira, minerar e caçar. O motor local valida a ação, cuida da sobrevivência e continua funcionando em falhas. Sem modelo conectado, o chat permanece na IA local. O teste do provedor usou respostas simuladas.

O inventário rolável inclui ferramentas e recursos novos. A picareta extrai minério, a lança e o arco permitem caça. Presas retornam gradualmente em terra livre, longe dos habitantes. A caça bem-sucedida rende carne, couro e osso. Ainda não há receitas para couro e osso. O sistema mantém os campos das primeiras ferramentas para compatibilidade com partidas antigas.

## Tramas, morte e moradias

Cada adulto pode roubar, ameaçar, brigar, matar, vingar, denunciar, proteger, fazer as pazes, monopolizar, formar bando, cobrar tributo, espalhar boato, chantagear, subornar, dar golpe ou romper. Nada é obrigatório: as possibilidades nascem do temperamento, do prompt e do que a pessoa viveu, e a IA dela (local, GPT ou Jev) decide. Na conversa você aconselha ou desaconselha; quem é pacífico recusa matar. Crianças nunca participam.

"Boatos do vale" fica dentro de Relações (tecla B). O autor de um crime só aparece quando o vale descobre. A morte é definitiva, também para o jogador: a despedida leva a criar outro personagem.

As casas vão da cabana ao prédio alto conforme a era do vale: veja `docs/MORADIAS.md`.

## Criar qualquer coisa, com matéria real

Nenhuma ideia é proibida: o morador ou o jogador pode pedir qualquer obra pelo nome. O que muda é o custo, sempre pela mesma regra (`apps/world-server/src/sim/matter.rs` e o livro de receitas em `civilization.rs`).

- **Obras simples** seguem saindo de madeira, pedra, fibra e metal.
- **Máquinas e obras industriais** exigem peças que o vale produz de verdade. O foguete leva liga de alumínio e cobre, motor, tanques, navegação, hidrogênio e oxigênio líquidos (água mais energia) e uma plataforma de concreto e aço.
- **Projetos esperando peças** ficam em Ações. A oficina alterna entre os planos do vale e os projetos das pessoas, e quem pediu segue a vida.
- **Invenções fora do catálogo** somam o que cada coisa citada no nome exige. O GPT ou o Ollama também pode propor os materiais; peça que ninguém sabe obter fica marcada assim.
- **Ideias impossíveis**, como o moto-perpétuo, viram um protótipo que falha e ensina o motivo.
- **Experimentos** não gastam mais o equipamento usado, como a refinaria ou o destilador.

O realismo é de jogo: cadeias e proporções coerentes, não um manual. Item novo sem arte própria usa uma parecida.

## Carpintaria

A madeira antiga representa toras. Com machado, uma árvore fornece duas toras e uma lenha. Uma tora vira três tábuas e uma lasca. Uma tábua dá dois cabos para picareta e lança. Duas tábuas permitem instalar um assoalho no abrigo, reduzindo o descanso de 12 para 9 ciclos.

O vale é lido em 64 células, de a1 a h8. Cada célula cobre 8 × 8 casas. A primeira passagem registra a célula no diário e no Mapa, com árvores, pedras, frutas, fibras, rio e abrigo vistos ali. A aba Mapa lista as células visitadas.

Depois das ferramentas, o habitante evolui com um projeto de vida: fogueira com lenha e lasca, casa de madeira, bancada, depósito, serraria e loja. Fogueira, lareira e fornalha consomem lenha enquanto estão acesas e apagam quando o combustível acaba. A casa de madeira tem paredes de tábua, porta, janelas e chaminé, distinta da cabana. Clique numa construção para ver quem fez e quem é o dono. Couro e osso viram roupa. Com a bancada, minério e lenha viram metal e depois uma picareta mais rápida.

## Blindagem do servidor

O servidor limita ritmo e tamanho de pedidos, nunca o que se cria no jogo. Há teto de conexões (geral, de jogadores e por endereço), prazo para quem conecta e não fala, ritmo de mensagens, falas, ações, tentativas de código e criação de personagens por endereço, bloqueio temporário de quem abusa e recusa de WebSocket aberto por páginas de outro site. No computador, sem NEXORIA_PUBLIC, o próprio loopback não é limitado. No Fly.io o IP vem de Fly-Client-IP; atrás de outro proxy, defina NEXORIA_CLIENT_IP_HEADER com o cabeçalho que ele sobrescreve, ou todos dividirão o mesmo limite. Ajustes: NEXORIA_MAX_CONNECTIONS (256), NEXORIA_MAX_PLAYERS (64), NEXORIA_MAX_PER_IP (24), NEXORIA_AI_SESSIONS (8, só com NEXORIA_AI_OPEN=1) e NEXORIA_ORIGINS (origens extras, separadas por vírgula, como a do cliente web hospedado no Vercel).
