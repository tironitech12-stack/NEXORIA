# NEXORIA no Android

O preset **Android** já está em `apps/client-godot/export_presets.cfg`: pacote `com.tironitech.nexoria`, arm64-v8a e armeabi-v7a, paisagem com sensor, tela cheia, só a permissão de internet. O script nunca baixa nem instala nada.

## 1. Conferir a máquina

```powershell
powershell -ExecutionPolicy Bypass -File scripts/android.ps1 -Conferir
```

| Item | Fonte oficial | Download |
|---|---|---|
| Modelos de exportação do Godot 4.8 | Godot: Editor > Gerenciar Modelos de Exportação | cerca de 1,35 GB |
| JDK 17 (Temurin) | https://adoptium.net/temurin/releases/?version=17 | cerca de 190 MB |
| SDK do Android: platform-tools, build-tools 36.1.0, platforms android-36 | https://developer.android.com/studio | cerca de 135 MB |

O Godot 4.8 também sabe instalar o JDK e o SDK: **Projeto > Setup Android Build...** Ele pede confirmação e pode baixar mais que o mínimo acima (NDK e CMake, usados só no build com Gradle).

## 2. Gerar o APK de teste

```powershell
powershell -ExecutionPolicy Bypass -File scripts/android.ps1
```

Sai em `build/android/NEXORIA-teste.apk`, assinado com uma chave de teste local. Instale com `adb install -r` ou copie para o aparelho.

## 3. Ligar no servidor

No celular, `127.0.0.1` é o próprio aparelho. No menu do jogo, toque em **Servidor** e informe o endereço, que fica salvo em `user://servidor.cfg`:

- mesma rede Wi-Fi, com `scripts/web.ps1 -Lan` no computador: `ws://IP-DO-COMPUTADOR:17342`;
- servidor publicado com HTTPS: `wss://seu-servidor`.

A chave do personagem vai para esse servidor. Em `ws://` ela passa sem criptografia: use só em rede de confiança. Cada aparelho tem a própria chave, então desinstalar o jogo perde o personagem.

## 4. Release

Crie a chave uma vez, **fora do repositório**, e guarde uma cópia (sem ela não há como atualizar o app). Use a mesma senha, só com letras e números, para a chave e o arquivo:

```powershell
keytool -genkeypair -keystore D:\chaves\nexoria.keystore -alias nexoria -keyalg RSA -validity 10000
```

Defina no terminal `GODOT_ANDROID_KEYSTORE_RELEASE_PATH`, `GODOT_ANDROID_KEYSTORE_RELEASE_USER` e `GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD`, aumente `version/code` no preset e rode `scripts/android.ps1 -Release`. A Play Store exige AAB, que precisa do build com Gradle: ainda não está configurado.

## Toque

`apps/client-godot/touch.gd` (Android e iOS) cuida de área segura, alvos de 44 pt, pinça, rolagem com o dedo, teclado, botão voltar e reconexão ao voltar para o app. No computador ela só liga para teste:

```powershell
$env:NEXORIA_TOUCH='1'; $env:NEXORIA_SAFE='47,0,47,21'   # pixels por ponto; margens esquerda, topo, direita, base
godot --path apps/client-godot --resolution 844x390
```

No vale, cartão, inventário e relógio começam recolhidos e abre um painel por vez; **Ações** e **Buscar** ficam nos atalhos de baixo.

Os ícones saem da arte do jogo com `scripts/android_icons.gd`.
