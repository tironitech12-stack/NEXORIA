# Plano de port para mobile · NEXORIA (Terra Viva)

Status: planejamento, 21/12/2026. Nada de mobile foi implementado ainda.
Decisão do dono do projeto: **os dois alvos, web no celular e Android nativo** (iOS fica para depois).

## 1. Ponto de partida (verificado no projeto)

| Item | Situação hoje |
|---|---|
| Cliente | Godot 4.8, GDScript, renderer `gl_compatibility` (bom para mobile), 1280x720, `stretch=canvas_items`, orientação `4` (paisagem por sensor) |
| Plataformas exportáveis | Só o preset **Web** (`export_presets.cfg`). Não há preset Android nem iOS |
| Web | Existe `web/` já exportado (wasm + pck). Servidor serve o cliente e o WebSocket na mesma porta |
| Toque | `emulate_mouse_from_touch=true`; `main.gd` já trata `InputEventScreenTouch`, `ScreenDrag` e `MagnifyGesture` (arrastar e pinça) |
| Rede | WebSocket JSON, snapshot **completo** a cada poll (~6 por segundo, `timer=0.16`), sem compressão, mapa inteiro (4.096 casas) em cada resposta |
| Servidor | Rust, SQLite, save do mundo inteiro em JSON a cada ciclo. `fly.toml` e `Dockerfile` existem (Fly.io, região `gru`) |
| Identidade | Chave de 64 hex em `user://local.key` (é a única credencial) |
| Ferramentas Android | **Nenhuma** nesta máquina: sem JDK, `adb`, Android SDK, e a pasta de export templates do Godot está vazia |
| iOS | Exige Mac, Xcode e conta Apple Developer. Não há nada disso |

## 2. Caminho escolhido: web e Android juntos

Web e Android compartilham o mesmo cliente Godot e as mesmas duas bases (servidor público e interface de toque), então o trabalho comum vem primeiro e as duas saídas andam em paralelo:

1. **Base comum:** servidor público seguro, tráfego reduzido e HUD adaptado ao toque (frentes A, B e C).
2. **Web no celular (PWA)** e **Android (APK, depois AAB)** em paralelo, cada um com o seu build (frente D para Android).
3. **iOS:** adiado. Exige Mac, Xcode e conta Apple Developer.

O jogo é online (servidor autoritativo). Não há modo offline no celular, e isso precisa ficar claro na loja e na tela inicial.

## 3. Frentes de trabalho

### A. Servidor público (bloqueia tudo)
O `VALIDACAO.md` diz para **não expor o serviço à internet**: a chave e as conversas ficam em texto claro e não há autenticação. Antes de qualquer lançamento:
- Publicar no Fly.io (ou similar) com disco persistente, TLS e `wss://`.
- Autenticação mínima: tokens assinados no lugar da chave crua, rate limit por conexão e por IP, limites de tamanho já existentes mantidos.
- Backup periódico do SQLite e política de retenção.
- Recuperação de conta (hoje perder `user://local.key` perde o personagem).
- Desligar no mobile a opção de chave OpenAI digitada (a chave passaria pela rede). O chat local por regras continua.

### B. Rede e desempenho
- **Medido em 21/12/2026** (servidor local de teste, 1 jogador, 60 polls): cada resposta tem em média **16,8 KB**, dos quais **12,5 KB são o mapa** (`tiles`), que quase nunca muda. Comprimida com zlib cai para **2,5 KB**.

| Poll por segundo | Sem compressão | Comprimido |
|---|---|---|
| 6,25 (hoje) | 105 KB/s, cerca de **370 MB por hora** | 16 KB/s, cerca de 55 MB/h |
| 2 | 34 KB/s, cerca de 118 MB/h | 5 KB/s, cerca de 18 MB/h |
| 1 | 17 KB/s, cerca de 59 MB/h | 2,5 KB/s, cerca de 9 MB/h |

  Ou seja: do jeito que está, 1 hora de jogo no 4G gasta cerca de 370 MB. Isso inviabiliza o mobile fora do Wi-Fi.
- Reduzir, em ordem de ganho: enviar o mapa só quando muda (some quase 75% do peso), comprimir as mensagens, poll mais lento quando nada acontece, e depois diferenças (deltas) em vez do snapshot completo. Meta inicial: abaixo de 5 KB/s por jogador.
- Qualidade padrão **Baixa/Média** no mobile (já existe em `Prefs`: 30 FPS, partículas reduzidas).
- Pausar a conexão quando o app vai para segundo plano e reconectar ao voltar (`NOTIFICATION_APPLICATION_PAUSED/RESUMED`).
- Medir bateria e temperatura em sessões de 30 minutos.

### C. Interface e entrada
- Alvos de toque de pelo menos 48 dp. O dock, a coluna de inventário e os botões `+`/`−` precisam de escala própria no celular.
- Tooltips dependem de mouse: trocar por toque longo ou toque simples (inventário, ícones).
- Área segura (notch, barra de gestos): usar `DisplayServer.get_display_safe_area()` e ancorar o HUD dentro dela.
- Teclado virtual para nome, conversa e diário, sem cobrir o campo de texto.
- Botão Voltar do Android mapeado para `Esc` (fecha painel, depois abre o menu).
- Conflito arrastar mapa x tocar em painel: separar zonas de toque. A pinça já existe e precisa ser testada em aparelho real.
- Layouts: celular 20:9 e 16:9, tablet, e paisagem fixa (decidir se retrato fica fora da v1).
- Atalhos de teclado (C, D, P, S, R, H, M) viram botões visíveis.
- Cursor de mão (pedido separado) só vale no desktop e na web com mouse.

### D. Build e publicação Android
Pré-requisitos a instalar (nada existe hoje): JDK 17, Android SDK (command-line tools, platform-tools, build-tools, plataforma alvo), export templates do Godot 4.8 e um keystore de assinatura (guardar fora do repositório, com cópia segura).
- Criar o preset Android: pacote (ex.: `tech.tironi.nexoria`, a confirmar), ícone adaptativo, splash, permissão apenas `INTERNET`, paisagem, arquitetura arm64.
- Verificar na data do lançamento o nível de API alvo exigido pela Google Play (não assumi um número).
- Play Console: conta de desenvolvedor (taxa única), política de privacidade, formulário de segurança de dados, classificação etária, textos e capturas em português.
- Usar AAB para a loja e APK para testes diretos.

### E. iOS (adiado)
Mac + Xcode, conta Apple Developer (anual), perfil de provisionamento, TestFlight, revisão da App Store. Só entra depois do Android estável.

### F. Qualidade
Matriz mínima de testes: um Android de entrada (2-3 GB de RAM), um intermediário, um tablet, Chrome Android e Safari iOS (para a web). Casos: criar personagem, jogar 30 minutos, trocar de app e voltar, perder e recuperar rede, girar a tela, silenciar (tecla M e botão), pausar áudio ao receber chamada.

## 4. Marcos

| Marco | Entrega | Depende de |
|---|---|---|
| M0 | Decisões abertas respondidas (seção 6) | você |
| M1 | Servidor público seguro + medição de tráfego | A, B |
| M2 | Web no celular utilizável (HUD adaptado ao toque, área segura, teclado) | C |
| M3 | APK Android de teste instalado em aparelho real | D, M2 |
| M4 | Otimização de rede e desempenho, ciclo de testes | B, F |
| M5 | Beta fechado na Play Store | M3, M4 |
| M6 | Lançamento Android, depois avaliar iOS | M5 |

Tamanhos: M1 grande, M2 médio, M3 pequeno a médio (muita configuração e pouco código), M4 médio. Não coloquei datas porque dependem de decisões e do aparelho de teste.

## 5. Riscos
- **Segurança:** publicar sem autenticação expõe chaves e conversas. É o item que mais pode atrasar.
- **Dados móveis:** snapshot completo sem compressão pode inviabilizar o jogo fora do Wi-Fi.
- **Custo de servidor** cresce com salas e jogadores simultâneos (24 salas × 16 pessoas hoje); SQLite síncrono não escala.
- **Mundo que só avança com o servidor ligado:** servidor 24 horas tem custo fixo.
- **Aprovação nas lojas:** política de privacidade, dados de chat e (se mantida) IA externa.

## 6. Decisões abertas (preciso de você)
1. ~~Primeiro alvo~~ **Respondido: os dois (web e Android).**
2. iOS entra no escopo? Você tem Mac e conta Apple?
3. Quem hospeda e paga o servidor, e o jogo terá conta ou continua só com chave local?
4. ~~Paisagem apenas na v1?~~ **Respondido: no navegador do celular o jogo funciona em pé e deitado; o app Android/iOS segue só deitado.**
5. Nome do app e da loja: "NEXORIA" ou "Terra Viva"? Pacote (`tech.tironi...`)?
6. A integração com OpenAI sai do mobile na v1?

## 7. Próximas ações imediatas
1. **Tráfego (servidor + cliente):** mapa só quando muda, mais compressão e poll adaptativo. É o maior ganho para o menor esforço e vale para web e Android.
2. **Toolchain Android** (precisa de downloads grandes, vou pedir confirmação): JDK 17, Android SDK, export templates do Godot 4.8 e um keystore de teste. Depois, criar o preset Android e gerar um APK de teste.
3. **HUD de toque:** alvos de 48 dp, área segura, teclado virtual e botão Voltar. Depende do HUD novo (inventário em coluna) que está em outro prompt, então convém fazer depois dele.
4. **Servidor público:** autenticação, limites e backup (frente A) antes de qualquer lançamento.

## 8. Web no celular

Feito: modo toque ligado sozinho no navegador do celular e tela em pé (menu, criação, HUD, painéis e janelas), com giro a qualquer momento.
Teste: `test_celular.gd`, com `NEXORIA_TOUCH=<pixels por ponto>` e `NEXORIA_SIZE=390x844`; as capturas saem em `NEXORIA_SHOTS`.

Também feito: botão de tela cheia no menu (no iPhone, a explicação de como instalar), manifesto com ícone, área segura do navegador e download menor.
- As músicas ficam fora do `index.pck`, em `web/index.musica-<faixa>.ogg`, e são baixadas quando tocam. Ao trocar uma faixa em `audio/music`, copie para `web` (o `Jogar web.cmd` copia sozinho; `check_web.py` acusa diferença).
- O Dockerfile cria cópias `.br` e `.gz`, e o servidor as entrega a quem aceita. Arquivo que não mudou volta como 304.

Falta: teste em aparelhos reais.
