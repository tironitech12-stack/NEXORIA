# NEXORIA no iPhone e no iPad

Estado: **estrutura pronta, app ainda não compilado**. O projeto foi preparado no Windows. Compilar, assinar e testar exige Xcode, que só existe no Mac.

## O que você precisa

| Para | Precisa de |
|---|---|
| Compilar e testar no simulador | Um Mac com Xcode **ou** o workflow `iOS` do GitHub. Sem conta paga |
| Instalar num iPhone seu | Um Mac com Xcode e uma conta Apple. A conta gratuita serve para teste pessoal, com validade curta |
| TestFlight e App Store | Conta no **Apple Developer Program** (paga, anual) |
| Jogar fora de casa | Servidor público com `wss://` (frente A do [plano](PLANO_MOBILE.md)) |

## Caminho 1: pelo GitHub, sem Mac

1. No GitHub, abra **Actions → iOS → Run workflow**. Ele nunca roda sozinho. Runner macOS pode ser cobrado em repositório privado: confira o plano antes.
2. O workflow baixa o Godot 4.8 e os templates oficiais, confere os SHA-256, exporta e compila para o simulador.
3. O resultado `NEXORIA-simulador` só abre no Simulador de um Mac. **Não instala em iPhone.**

### Assinatura e TestFlight

No portal da Apple, registre o identificador `com.tironitech.nexoria`, crie um certificado **Apple Distribution** e um perfil **App Store** para ele, e crie o app no App Store Connect.

No GitHub, crie o ambiente **antes** de cadastrar qualquer segredo:

1. Em **Settings → Environments → New environment**, crie `ios-release`.
2. Marque **Required reviewers** e escolha quem aprova cada envio.
3. Em **Deployment branches and tags**, escolha **Selected branches and tags** e libere só `main`.
4. Cadastre os segredos abaixo em **Environment secrets**, dentro do `ios-release`.

**Não use os segredos do repositório** (Settings → Secrets and variables → Actions): eles ficam ao alcance de workflows de qualquer branch. No ambiente, só a `main` aprovada consegue lê-los. Se o ambiente não existir, o GitHub o cria sem nenhuma proteção: por isso os passos 2 e 3 são obrigatórios.

| Segredo | Conteúdo |
|---|---|
| `IOS_TEAM_ID` | Team ID, 10 caracteres |
| `IOS_CERTIFICATE_P12` | Certificado com chave privada (.p12) em base64 |
| `IOS_CERTIFICATE_PASSWORD` | Senha do .p12 |
| `IOS_PROFILE` | Arquivo .mobileprovision em base64 |
| `ASC_KEY_P8` | Texto da chave .p8 da API do App Store Connect |
| `ASC_KEY_ID`, `ASC_ISSUER_ID` | Identificadores dessa chave |

Rode o workflow na `main`. Com **assinar** marcado, ele gera o `.ipa` assinado (quatro primeiros segredos), só para conferir a assinatura: o arquivo não é publicado. Com **testflight** marcado, assina e envia ao TestFlight (todos os segredos). Os dois esperam a aprovação do revisor. Em outras branches, só a compilação para o simulador roda, sem acesso a segredos. Nunca coloque esses valores no git.

## Caminho 2: num Mac

1. Instale o Xcode, o Godot 4.8 e os templates de exportação (Editor → Gerenciar templates).
2. `bash scripts/ios.sh simulador` compila para o simulador. `bash scripts/ios.sh projeto` só gera `build/ios/NEXORIA.xcodeproj`.
3. Para instalar num iPhone, rode `IOS_TEAM_ID=SEUTIME bash scripts/ios.sh projeto`, abra o projeto no Xcode, escolha o aparelho e clique em Run.

Se o Godot não estiver em `/Applications`, defina `GODOT=/caminho/do/Godot`. O script apaga e recria `build/ios` a cada execução.

## Conexão com o servidor

- O endereço padrão é `ws://127.0.0.1:17342`. **No iPhone, isso é o próprio iPhone**: sem um endereço configurado no jogo, ele não conecta. No simulador funciona, porque ele usa a rede do Mac.
- **Internet: use sempre `wss://`.** A chave do personagem e as conversas passam por essa conexão.
- **O iOS não vai barrar `ws://` por você.** O App Transport Security vale para as APIs de URL da Apple (URLSession). O WebSocket do Godot usa sockets próprios, [fora do alcance do ATS](https://developer.apple.com/documentation/security/preventing-insecure-network-connections). Quem precisa recusar `ws://` fora da rede local é o próprio jogo.
- O preset declara `NSAllowsLocalNetworking`, a exceção mínima do ATS para rede local. Não liberamos conexões inseguras em geral (`NSAllowsArbitraryLoads`).
- Na rede local, o iOS [pede permissão](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy) na primeira conexão com o texto de `NSLocalNetworkUsageDescription`. Se a pessoa negar, a reativação fica em Ajustes → Privacidade e Segurança → Rede Local.

## Privacidade

O Godot gera o `PrivacyInfo.xcprivacy` a partir do preset. O que foi declarado, conforme o código:

| Dado | Por quê |
|---|---|
| ID de usuário | Chave aleatória de `user://local.key`, enviada em cada conexão |
| Conteúdo do jogo | Nome e estado do personagem, salvos no servidor |
| Outros conteúdos do usuário | Conversas, texto de personalidade e boneco desenhado |

Tudo serve só para o jogo funcionar e está ligado à chave do jogador. Não há rastreamento, anúncios, análise de uso, localização, câmera nem microfone. Os motivos de API (data de arquivo, tempo ligado, espaço em disco) são os padrões do Godot.

Antes de enviar à loja:

- Preencha o questionário de privacidade do App Store Connect com os mesmos dados e publique uma política de privacidade.
- Se o servidor usar a OpenAI, mensagens, personalidade e estado do personagem saem para ela. A Apple exige avisar e **pedir consentimento** antes de enviar dados pessoais a uma IA de terceiros ([regra 5.1.2](https://developer.apple.com/app-store/review/guidelines/)). O jogo ainda não faz isso.
- A tela "Modelo e personalidade" mostra, em apps nativos, o campo de chave da OpenAI. Sem `wss://`, a chave viajaria em texto claro. Esconda esse campo no celular.
- O template do Godot inclui descrições vazias de câmera, microfone e fotos. O jogo não usa nenhuma. Se a Apple reclamar no envio, trate ali.

## Ícone e abertura

Ficam em `apps/client-godot/ios/`, desenhados pela própria `intro.gd`. Para refazer, com o projeto já importado:

`godot --path apps/client-godot --script ../../scripts/ios_art.gd`

O Godot cria os tamanhos menores a partir do ícone de 1024. O `.gdignore` mantém esses arquivos fora dos builds de web e Android.

## Limitações

- iOS 15 ou mais novo, só paisagem, só arm64.
- Falta testar em aparelho: toque, área segura, teclado, desempenho, bateria e volta do segundo plano.
- O workflow usa a imagem `macos-26`. Quando o GitHub a aposentar, ou a Apple exigir um Xcode mais novo, atualize essa linha.
- O template oficial pode trazer o simulador só em x86_64. O script detecta isso. Nesse caso, um Mac Apple Silicon precisa do Rosetta e de um simulador que aceite x86_64.
