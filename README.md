# Terra Viva · NEXORIA

[Atributos, motores, testes e limitações atuais](docs/ESTADO_DO_JOGO.md)

**Modo contínuo no Windows** — feche a partida anterior antes de abrir Mundo continuo.cmd. Mantenha a janela do servidor aberta. Feche o Godot e volte por Jogar.cmd. Pressione Enter na janela do servidor para parar. O jogo grava em SQLite a cada ciclo. Se deixar o mundo ativo, seu personagem pode morrer. Não há avanço com o computador desligado ou suspenso. O modo local comum encerra o servidor quando o cliente original é fechado.

Na criação, abra Atributos e objetivos. Depois, veja Pessoa, Ciência e Diário → Memórias. Pergunte sobre saúde, objetivos, recursos, crenças ou lembranças.

Protótipo desktop em português. No Windows preparado, abra **Jogar.cmd**. Mantenha a janela do lançador aberta. O servidor encerra quando o jogo fecha. Abra Criar habitante, digite o nome e escolha aparência e perfil. Na demo, use as setas no topo para alternar entre 12 habitantes. Os dois mundos têm estados separados.

Arraste o mapa com o botão esquerdo, use a roda para aproximar, Seguir para centralizar e F11 para tela cheia. Na conversa experimente “E a água?”, “Está com fome?” ou “Como vai o abrigo?”. As respostas são locais e baseadas em regras. Um conselho de água pode mudar a prioridade temporária. Nenhuma mensagem concede itens ou técnicas.

![Captura da demo](docs/jogo.png)

## Instalação e execução

- Cliente Godot 4.8 padrão. Defina GODOT com o caminho do executável caso ele não esteja no PATH ou em Downloads no Windows.
- Para recompilar, instale Rust estável com Cargo e compilador C compatível. Testado com Rust 1.100.1 GNU e MinGW-w64 no Windows. Confirme com `cargo --version`, `rustc --version` e `godot4 --version`. O build inicial baixa crates. A execução local dispensa rede externa e chaves.
- Windows com PowerShell — `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Build`. Nesta máquina o script também reconhece a instalação isolada em D:\NexoriaBuild. O binário terra-viva-server.exe é ignorado pelo Git e reconstruído quando ausente.
- Linux — instale o compilador C da distribuição, Rust e Godot. Rode `sh scripts/dev.sh`. Linux ainda não foi validado.
- Servidor independente — `cargo run --locked`. Em outro terminal, `godot4 --path apps/client-godot`. Para importar um checkout novo, antes rode `godot4 --headless --path apps/client-godot --import`. Nesse modo o mundo continua sem cliente até interromper o servidor. Evite dois servidores na porta 17342.
- Dados — O servidor prioriza NEXORIA_DB, depois o caminho de save-path.local e por último terra.sqlite na raiz. Nesta instalação, o banco ativo está em D:/NEXORIA-Saves/terra.sqlite. O arquivo na raiz ficou como backup. Com save-path.local presente o servidor exige que o banco exista. Falhas de escrita pausam a simulação, com nova tentativa a cada três segundos. A identidade local fica em user://local.key, normalmente %APPDATA%\Godot\app_userdata\Terra Viva no Windows. Preserve a chave e o banco juntos. Há uma vida ativa por chave no mundo normal. Depois da morte, Nova vida cria outra pessoa.
- **Reiniciar os dois mundos de desenvolvimento** — com o servidor parado, mova o banco e eventuais arquivos auxiliares para uma pasta de backup. A próxima execução começa do zero. O tempo parado não conta.

## Validação

Execute `cargo fmt --check`, `cargo check --locked`, `cargo test --locked`, `cargo clippy --all-targets --locked` e `cargo run --locked -- --bench`. No Windows o ambiente GNU específico desta máquina está configurado no bloco de build do script. Para reproduzir a captura use `powershell -ExecutionPolicy Bypass -File scripts/dev.ps1 -Smoke` com o servidor parado. Para o fluxo automatizado use um servidor com NEXORIA_DB apontando para um arquivo novo e execute `godot4 --headless --path apps/client-godot --script res://test_flow.gd --quit-after 900`. Confira FLOW OK.

Arte original gerada por scripts/art.py com Python e Pillow. Os PNGs prontos estão no projeto. As referências visuais serviram de orientação. Veja [arquitetura e limites](docs/VALIDACAO.md).
## Atualização de exploração e IA

Jogar.cmd inicia em IA local. Na criação, use IA local / Escolher GPT e Consultar modelos. A chave digitada passa pelo WebSocket local de loopback e permanece em memória durante a sessão. Na aba Pessoa, use Editar IA e personalidade. O prompt de até 1.500 caracteres é salvo no banco local. Jogar com OpenAI.cmd aceita OPENAI_API_KEY do ambiente ou solicita entrada oculta para a sessão. Requer Python 3 e a identidade criada pelo lançamento local. Consulte a lista em Decisões durante a criação ou em Pessoa durante a partida. O seletor lista todos os IDs devolvidos pela conta, com busca. A disponibilidade na lista não garante compatibilidade com Responses ou saldo. Volte a IA local para interromper novas sugestões. A seleção do modelo persiste, a chave digitada não é gravada pelo jogo.

No modo online, o servidor pode consultar o modelo uma vez a cada dois minutos reais enquanto estiver rodando, inclusive no menu. Pode haver cobrança. Envia o prompt de personalidade, perfil, traços, necessidades e inventário. A IA local interpreta termos específicos como explorar, cauteloso, mineração, vegetariano e não caçar. Ao conversar com um modelo conectado, cada envio pode gerar uma chamada adicional com nome, mensagem, dois turnos anteriores, prompt, eventos recentes e estado do personagem. O texto de resposta não altera o mundo. A origem aparece no chat e erros mantêm a resposta local. O modelo sugere uma prioridade entre explorar, coletar madeira, minerar e caçar. O motor local valida a ação, cuida da sobrevivência e continua funcionando em falhas. O chat continua local. O teste do provedor usou respostas simuladas.

O inventário rolável inclui ferramentas e recursos novos. A picareta extrai minério, a lança e o arco permitem caça. Presas retornam gradualmente em terra livre, longe dos habitantes. A caça bem-sucedida rende carne, couro e osso. Ainda não há receitas para couro e osso. O sistema mantém os campos das primeiras ferramentas para compatibilidade com partidas antigas.

## Carpintaria

A madeira antiga representa toras. Com machado, uma árvore fornece duas toras e uma lenha. Uma tora vira três tábuas e uma lasca. Uma tábua dá dois cabos para picareta e lança. Duas tábuas permitem instalar um assoalho no abrigo, reduzindo o descanso de 12 para 9 ciclos. Lenha e lascas ainda não possuem uso posterior.
