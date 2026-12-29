<picture>
  <source media="(max-width: 599px) and (prefers-color-scheme: dark)" srcset="assets/readme/capa-celular-escuro.png">
  <source media="(max-width: 599px)" srcset="assets/readme/capa-celular-claro.png">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/capa-escuro.png">
  <img src="assets/readme/capa-claro.png" alt="Bali.Audio · Escolha onde o som toca. Uma pessoa troca a saída de som entre fones de ouvido e uma caixa." width="1280">
</picture>

<h1 align="center">Bali.Audio</h1>

<p align="center">Escolha a saída de áudio no Windows 11 por um atalho de teclado. Personalize a lista de dispositivos e defina onde cada aplicativo toca.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Vers%C3%A3o-0.1.0-2347B0?style=flat-square" alt="Versão 0.1.0">
  <img src="https://img.shields.io/badge/Windows-11-525A68?style=flat-square" alt="Windows 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-525A68?style=flat-square" alt="Licença MIT"></a>
</p>

<p align="center">
  <a href="#começar-a-usar">Começar a usar</a> &nbsp; / &nbsp;
  <a href="#demonstração-e-recursos">Ver recursos</a> &nbsp; / &nbsp;
  <a href="#documentação-e-ajuda">Documentação</a>
</p>

---

## Sobre o projeto

O Bali.Audio fica na bandeja do Windows. Abra o painel, escolha uma saída e o Windows passa a tocar o som nela. O aplicativo usa as configurações do sistema, sem instalar drivers nem processar o áudio. Funciona localmente, sem conta.

- **Você troca em um gesto.** `Ctrl+Alt+A` abre o painel e `Ctrl+Alt+S` passa para a próxima saída sem abrir nada. Os dois atalhos podem ser trocados.
- **Você só vê o que usa.** Você escolhe quais saídas aparecem e dá a cada uma o nome e o ícone que quiser.
- **O som vai sozinho para o lugar certo.** Conectou o fone, ele vira a saída padrão. Abriu o jogo, o som vai para a TV e volta quando o jogo fecha.

## Demonstração e recursos

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/painel-escuro.png">
  <img src="assets/painel-claro.png" alt="Painel com o volume em 42, o fone de ouvido em uso, o Spotify mandado para o Echo Dot e o Chrome tocando na saída padrão" width="360">
</picture>

<sub>O painel 0.1.0 renderizado fora do Windows, com dados de exemplo e um fundo liso no lugar do acrílico do sistema.</sub>

Como funciona:

1. O ícone da bandeja mostra a saída em uso: fone, alto-falante, TV ou alto-falante inteligente.
2. `Ctrl+Alt+A` ou um clique no ícone abre o painel no canto da tela, como o painel do Windows.
3. Você clica numa saída e o painel fecha. Para mudar um aplicativo só, abra o app em **Aplicativos** e escolha a saída dele.

### O que você consegue fazer

- Trocar a saída padrão pelo painel, pelas teclas 1 a 9 ou pelo atalho de próxima saída. Esse atalho mostra o painel por um instante, sem tirar o foco da janela em uso.
- Escolher quais saídas aparecem, com nome e ícone próprios: fone, headset, alto-falante, TV ou alto-falante inteligente.
- Mandar cada aplicativo para uma saída diferente. O Windows guarda essa escolha mesmo depois que o app fecha.
- Ver quais apps estão tocando agora e ocultar os que só deixam o som aberto, como ferramentas que tratam o áudio.
- Fazer uma saída virar a padrão assim que ela é conectada.
- Ligar um programa a uma saída: enquanto ele está aberto, o som vai para lá, e quando ele fecha, volta para a anterior.
- Mudar o volume pelo painel ou rolando o mouse sobre o ícone da bandeja. O botão do meio deixa sem som.
- Usar o painel nos temas claro e escuro, com a cor de destaque do seu Windows.

Tudo isso fica na tela **Personalizar**, aberta pela engrenagem do painel:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/personalizar-escuro.png">
  <img src="assets/personalizar-claro.png" alt="Tela Personalizar com as saídas do painel, o uso automático ao conectar, um programa ligado à TV, os aplicativos ocultos e os dois atalhos" width="360">
</picture>

<sub>A tela Personalizar, também renderizada com dados de exemplo.</sub>

## Começar a usar

Ainda não há instalador. Por enquanto o Bali.Audio é compilado a partir do código.

Requisitos:

| Requisito | Por quê |
| --- | --- |
| Windows 11 | O painel usa o WebView2 que acompanha o sistema. |
| [Rust](https://rustup.rs) estável | Compila o aplicativo. |
| Visual Studio Build Tools com a carga **Desenvolvimento para desktop com C++** | O Rust usa o compilador da Microsoft no Windows. |

1. Baixe e compile:

```powershell
git clone https://github.com/ba-lison/bali-audio.git
cd bali-audio\src-tauri
cargo build --release
```

2. Abra o aplicativo:

```powershell
.\target\release\bali-audio.exe
```

3. Clique no ícone da bandeja ou aperte `Ctrl+Alt+A`. Na primeira vez o painel mostra todas as saídas. Use a engrenagem para escolher as suas.

As preferências ficam em `%APPDATA%\dev.bali.audio\config.json`.

### Estrutura

| Pasta ou arquivo | Conteúdo |
| --- | --- |
| `src/` | Painel em HTML, CSS e JavaScript, sem framework |
| `src-tauri/src/audio.rs` | Saídas, volume e saída por aplicativo |
| `src-tauri/src/bandeja.rs` | Ícone da bandeja, rolagem do mouse e sem som |
| `src-tauri/src/vigia.rs` | Uso automático ao conectar e programas ligados a saídas |
| `src-tauri/src/config.rs` | Preferências salvas |

Para rodar os testes: `cargo test`, dentro de `src-tauri`. Eles leem as saídas reais do computador e reaplicam a saída e o volume atuais, sem mudar o som.

## Documentação e ajuda

| Assunto | Onde consultar |
| --- | --- |
| Problemas e sugestões | [Issues](https://github.com/ba-lison/bali-audio/issues) |
| Preferências salvas | `%APPDATA%\dev.bali.audio\config.json` |

Para desfazer a escolha de um aplicativo, selecione **Saída padrão** no painel. Se a saída demorar a mudar, pause e retome a reprodução. Para redefinir todas as saídas, abra Configurações > Sistema > Som > Mixer de volume > Redefinir.

O suporte ao Windows 10 não está confirmado.

### Limites conhecidos

- Trocar a saída padrão e a saída de cada app usa interfaces internas do Windows, sem documentação pública. Uma atualização grande do sistema pode quebrar essas partes.
- Cuida só das saídas de som. Microfones ficam de fora.
- Ainda não tem instalador nem opção de abrir junto com o Windows.
- O painel abre no monitor principal.

### Créditos e materiais de terceiros

Feito com [Tauri](https://tauri.app). Os ícones do painel vêm da fonte Segoe Fluent Icons, que faz parte do Windows e não está neste repositório. Spotify, Chrome, Discord e Echo Dot aparecem nas imagens só como exemplos. Echo e Alexa são marcas da Amazon. Este projeto é independente e não tem afiliação com a Microsoft nem com as outras marcas citadas.

## Autoria e licença

Desenvolvido por [Alison Cruz](https://github.com/ba-lison) · **BALISON**.

Distribuído sob a [licença MIT](LICENSE).

---

<p align="center">
  <a href="https://github.com/ba-lison">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/readme/assinatura-escuro.svg">
      <img src="assets/readme/assinatura-claro.svg" alt="Alison · BALISON" width="110">
    </picture>
  </a>
  <br>
  <sub>Tecnologia com traço humano.</sub>
</p>
