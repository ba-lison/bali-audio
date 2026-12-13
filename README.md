<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/capa-escuro.png">
  <img src="assets/capa-claro.png" alt="Bali.Audio · A saída de som do Windows num atalho, só com o que você usa" width="1280">
</picture>

<h1 align="center">Bali.Audio</h1>

<p align="center">No Windows, trocar do fone para a caixa de som passa por um painel que lista até as saídas que você nunca usa. O Bali.Audio abre um painel com a cara do Windows 11, só com as suas saídas, num atalho de teclado. Você clica e o som muda, e cada aplicativo pode tocar numa saída diferente.</p>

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

Quem alterna entre fone, caixa de som e TV conhece estas situações:

- Você coloca o fone e o som continua saindo na caixa até você achar o painel certo.
- O painel do Windows mostra saídas virtuais e portas HDMI que você nunca usa.
- Você quer a música na caixa e o jogo no fone, e essa opção fica escondida em Configurações.
- Vai jogar na TV e precisa lembrar de trocar a saída antes de começar e depois de terminar.

O Bali.Audio fica na bandeja do Windows e resolve isso num painel pequeno, no mesmo canto e no mesmo estilo do painel de som do sistema. Ele usa as configurações de áudio do próprio Windows: não instala driver e não processa o som.

O que muda:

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
| Windows 11 | É o sistema testado. O painel usa o WebView2, que já vem no Windows 11. |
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

### Dúvidas

**Precisa de internet ou de conta?** Não. O aplicativo roda só no seu computador e não envia nada.

**E se a saída de um app ficar errada?** Abra o app no painel e escolha **Saída padrão**. Também dá para limpar tudo em Configurações > Sistema > Som > Mixer de volume > Redefinir.

**Por que um app não mudou de saída?** Alguns aplicativos só trocam quando reiniciam o som. Pause e dê play de novo.

**Funciona no Windows 10?** Não foi testado.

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
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/assinatura-escuro.svg">
    <img src="assets/assinatura-claro.svg" alt="Alison · BALISON" width="280">
  </picture>
  <br>
  <sub>Tecnologia com traço humano.</sub>
</p>
