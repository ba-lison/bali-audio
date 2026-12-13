const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// Ícones: glifos da fonte Segoe Fluent Icons (a do sistema) e um desenhado
// no mesmo traço: o Echo Dot, esfera com o anel de luz da Alexa.
const ALEXA = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">'
  + '<path d="M3.92 11.6A6 6 0 1 1 12.08 11.6" fill="none" stroke="currentColor"/>'
  + '<ellipse cx="8" cy="11.9" rx="4.1" ry="1.1" fill="none" stroke="var(--alexa)" stroke-width="1.3"/></svg>';
const ICONES = { fone: '', headset: '', 'alto-falante': '', tv: '', alexa: ALEXA };
const TIPOS = Object.keys(ICONES);

const $ = (s) => document.querySelector(s);
const painel = $('#painel');
const conteudo = $('#conteudo');
const rodape = $('#rodape');
let config = { atalho_painel: '', atalho_trocar: '', favoritos: [], perfis: [] };
let dispositivos = [];
let vol = { nivel: 0, mudo: false };
let apps = [];
let appAberto = null; // pid do app com a lista de saídas expandida
let modo = 'lista';
let timer;

function el(tag, props = {}, ...filhos) {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...filhos);
  return e;
}

function icone(tipo) {
  const s = el('span', { className: 'icone' });
  const v = ICONES[tipo] ?? ICONES['alto-falante'];
  if (v.startsWith('<')) s.innerHTML = v; else s.textContent = v;
  return s;
}

const casa = (d, f) => d.nome.toLowerCase().includes(f.procura.toLowerCase());
const curto = (nome) => nome.replace(/\s*\(.*\)\s*$/, '');

function teclas(atalho) {
  const nomes = { ctrl: 'Ctrl', alt: 'Alt', shift: 'Shift', super: 'Win' };
  return (atalho || '').split('+').filter(Boolean)
    .map((t) => el('kbd', { textContent: nomes[t] ?? t.replace(/^(Key|Digit|Numpad)/, '') }));
}

async function carregar() {
  try {
    [config, dispositivos, vol, apps] = await Promise.all([invoke('config_ler'), invoke('listar'), invoke('volume'), invoke('apps')]);
  } catch (e) { console.error(e); }
}

const mostrar = (foco = true) => invoke('mostrar', { altura: painel.offsetHeight, foco });
const esconder = () => invoke('esconder');

function animar() {
  painel.classList.remove('entrando');
  void painel.offsetWidth; // reinicia a animação
  painel.classList.add('entrando');
}

/** Mostra o painel um instante, sem roubar o foco, e esconde sozinho. */
async function avisar() {
  if (modo === 'editar') return;
  const visivel = document.hasFocus();
  await carregar();
  desenharLista();
  if (visivel) return;
  await mostrar(false);
  clearTimeout(timer);
  timer = setTimeout(() => { if (!document.hasFocus()) esconder(); }, 1600);
}

// ---------- Volume ----------

function glifoVolume(v) {
  if (v.mudo) return '';
  const n = Math.round(v.nivel * 100);
  return n === 0 ? '' : n < 34 ? '' : n < 67 ? '' : '';
}

function linhaVolume() {
  const n = Math.round(vol.nivel * 100);
  const botao = el('button', { className: 'icone-botao', textContent: glifoVolume(vol), title: vol.mudo ? 'Ativar o som' : 'Desativar o som' });
  botao.ariaLabel = botao.title;
  const valor = el('span', { className: 'valor', textContent: n });
  const barra = el('input', { type: 'range', min: 0, max: 100, step: 1, value: vol.mudo ? 0 : n, ariaLabel: 'Volume' });
  const pinta = () => barra.style.setProperty('--p', `${barra.value}%`);
  pinta();
  barra.oninput = async () => {
    pinta();
    valor.textContent = barra.value;
    vol = await invoke('definir_volume', { nivel: barra.value / 100 });
    botao.textContent = glifoVolume(vol);
  };
  botao.onclick = async () => {
    vol = await invoke('alternar_mudo');
    botao.textContent = glifoVolume(vol);
    barra.value = vol.mudo ? 0 : Math.round(vol.nivel * 100);
    valor.textContent = barra.value;
    pinta();
  };
  return el('div', { className: 'volume' }, botao, barra, valor);
}

// ---------- Lista (o painel do dia a dia) ----------

/** Saídas conectadas do painel: as favoritas, ou todas enquanto nenhuma foi escolhida. */
function saidasDoPainel() {
  if (!config.favoritos.length) {
    return dispositivos.map((d) => ({ ...d, f: { procura: d.nome, nome: curto(d.nome), icone: 'alto-falante' } }));
  }
  return config.favoritos.flatMap((f) => {
    const d = dispositivos.find((x) => casa(x, f));
    return d ? [{ ...d, f }] : [];
  });
}

function desenharLista() {
  painel.dataset.modo = 'lista';
  $('#titulo').textContent = 'Saída de som';
  $('#atalho').replaceChildren(...teclas(config.atalho_painel));

  const itens = saidasDoPainel();
  const ul = el('ul', { role: 'listbox', ariaLabel: 'Dispositivo de saída' });
  if (!itens.length) ul.append(el('li', { className: 'vazio', textContent: 'Nenhuma saída favorita conectada' }));
  for (const it of itens) {
    const li = el('li', { tabIndex: 0, title: it.nome, role: 'option' },
      icone(it.f.icone), el('span', { className: 'nome', textContent: it.f.nome }));
    li.setAttribute('aria-selected', it.padrao);
    li.onclick = () => escolher(it.id, li);
    ul.append(li);
  }
  conteudo.replaceChildren(linhaVolume(), el('p', { className: 'secao', textContent: 'Dispositivos' }), ul);
  const visiveis = apps.filter((a) => !oculto(a));
  if (visiveis.length) conteudo.append(...secaoApps(visiveis));

  const mais = el('button', { className: 'link', textContent: 'Mais configurações de volume' });
  mais.onclick = () => invoke('configuracoes');
  const engrenagem = el('button', { className: 'icone-botao', title: 'Personalizar', ariaLabel: 'Personalizar', textContent: '' });
  engrenagem.onclick = editar;
  rodape.className = '';
  rodape.replaceChildren(mais, engrenagem);
}

// ---------- Saída por aplicativo ----------
// Cada app com som mostra para onde está tocando; o clique abre as opções ali mesmo,
// como as subpáginas do painel do Windows.

const mesmoId = (a, b) => a.toLowerCase() === b.toLowerCase();

function saidasParaApps() {
  const conectados = saidasDoPainel().map((d) => ({ id: d.id, nome: d.f.nome }));
  return [{ id: '', nome: 'Saída padrão' }, ...conectados];
}

function nomeDaSaida(id) {
  if (!id) return 'Padrão';
  const fav = saidasParaApps().find((s) => s.id && mesmoId(s.id, id));
  if (fav) return fav.nome;
  const d = dispositivos.find((x) => mesmoId(x.id, id));
  return d ? curto(d.nome) : 'Outra saída';
}

// Recolher a seção é preferência deste computador; sem armazenamento, fica aberta.
const lembrar = {
  ler: () => { try { return localStorage.getItem('apps-recolhidos') === '1'; } catch { return false; } },
  gravar: (v) => { try { localStorage.setItem('apps-recolhidos', v ? '1' : '0'); } catch {} },
};

function tocandoAgora() {
  return el('span', { className: 'tocando', title: 'Tocando agora', ariaLabel: 'Tocando agora' },
    el('i'), el('i'), el('i'));
}

const oculto = (app) => (config.apps_ocultos || []).some((n) => n.toLowerCase() === app.nome.toLowerCase());

async function ocultarApp(app) {
  const novo = { ...config, apps_ocultos: [...(config.apps_ocultos || []), app.nome] };
  try { await invoke('config_salvar', { config: novo }); config = novo; } catch (e) { console.error(e); }
  appAberto = null;
  desenharLista();
  mostrar();
}

function secaoApps(apps) {
  const recolhido = lembrar.ler();
  const qtd = apps.filter((a) => a.tocando).length;
  const cabeca = el('button', { className: 'secao secao-botao', ariaExpanded: !recolhido },
    el('span', { textContent: 'Aplicativos' }),
    el('span', { className: 'contagem', textContent: qtd ? `${qtd} tocando` : `${apps.length}` }),
    el('span', { className: 'icone seta', textContent: '' }));
  cabeca.onclick = () => { lembrar.gravar(!recolhido); appAberto = null; desenharLista(); mostrar(); };
  if (recolhido) return [cabeca];

  const caixa = el('div', { className: 'apps' });
  for (const app of apps) {
    const aberto = appAberto === app.pid;
    const linha = el('button', { className: `app${app.tocando ? '' : ' parado'}`, ariaExpanded: aberto, title: `Saída de ${app.nome}` },
      el('span', { className: 'nome', textContent: app.nome }),
      app.tocando ? tocandoAgora() : '',
      el('span', { className: `saida${app.saida ? ' escolhida' : ''}`, textContent: nomeDaSaida(app.saida) }),
      el('span', { className: 'icone seta', textContent: '' }));
    linha.onclick = () => { appAberto = aberto ? null : app.pid; desenharLista(); mostrar(); };
    caixa.append(linha);
    if (!aberto) continue;
    const opcoes = el('div', { className: 'opcoes', role: 'radiogroup', ariaLabel: `Saída de ${app.nome}` });
    for (const s of saidasParaApps()) {
      const marcado = s.id ? mesmoId(s.id, app.saida) : !app.saida;
      const op = el('button', { className: 'opcao', role: 'radio', ariaChecked: marcado },
        el('span', { className: 'icone', textContent: marcado ? '' : '' }),
        el('span', { className: 'nome', textContent: s.nome }));
      op.onclick = async () => {
        try {
          await invoke('rotear', { pid: app.pid, id: s.id });
          app.saida = s.id;
        } catch (e) { console.error(e); }
        appAberto = null;
        desenharLista();
        mostrar();
      };
      opcoes.append(op);
    }
    const esconderApp = el('button', { className: 'opcao ocultar' },
      el('span', { className: 'icone' }), el('span', { className: 'nome', textContent: 'Ocultar do painel' }));
    esconderApp.onclick = () => ocultarApp(app);
    opcoes.append(esconderApp);
    caixa.append(opcoes);
  }
  return [cabeca, caixa];
}

// Escolheu: a pílula anda para a saída nova e o painel fecha logo depois.
async function escolher(id, li) {
  for (const x of conteudo.querySelectorAll('[role=option]')) x.setAttribute('aria-selected', x === li);
  try {
    await invoke('definir', { id });
    setTimeout(esconder, 180);
  } catch (e) { console.error(e); abrir(); }
}

async function abrir() {
  modo = 'lista';
  appAberto = null;
  clearTimeout(timer);
  await carregar();
  desenharLista();
  animar();
  await mostrar();
  (conteudo.querySelector('[aria-selected="true"]') || conteudo.querySelector('[role=option]'))
    ?.focus({ preventScroll: true });
}

// ---------- Personalizar ----------

function alternador(ligado, rotulo, aoMudar) {
  const c = el('input', { type: 'checkbox', className: 'alternador', checked: ligado, ariaLabel: rotulo });
  c.onchange = () => aoMudar(c.checked);
  return c;
}

async function editar() {
  modo = 'editar';
  clearTimeout(timer);
  await invoke('atalhos_pausar');
  const abertos = await invoke('programas').catch(() => []);

  // Favoritos primeiro, na ordem do painel (inclusive os desconectados, para não se perderem);
  // depois as outras saídas ativas, desmarcadas.
  const linhas = config.favoritos.map((f) => {
    const d = dispositivos.find((x) => casa(x, f));
    return { ...f, original: d?.nome ?? f.procura, mostrar: true, conectado: !!d };
  });
  for (const d of dispositivos) {
    if (!config.favoritos.some((f) => casa(d, f))) {
      linhas.push({ procura: d.nome, original: d.nome, nome: curto(d.nome), icone: 'alto-falante', ao_conectar: false, mostrar: false, conectado: true });
    }
  }
  const atalhos = { atalho_painel: config.atalho_painel, atalho_trocar: config.atalho_trocar };
  const perfis = (config.perfis || []).map((p) => ({ ...p }));
  const ocultos = [...(config.apps_ocultos || [])];

  // Aplicativos ocultos: cada um com um botão para voltar ao painel.
  const ocultosLista = el('div');
  function desenharOcultos() {
    if (!ocultos.length) {
      ocultosLista.replaceChildren(el('p', { className: 'dica', textContent: 'Nenhum. Para ocultar um app, abra as opções dele no painel.' }));
      return;
    }
    ocultosLista.replaceChildren(...ocultos.map((nome, i) => {
      const mostrarDeNovo = el('button', { className: 'botao', textContent: 'Mostrar' });
      mostrarDeNovo.onclick = () => { ocultos.splice(i, 1); desenharOcultos(); mostrar(); };
      return el('div', { className: 'campo' }, el('span', { textContent: nome }), mostrarDeNovo);
    }));
  }
  desenharOcultos();
  const rotulo = (l) => l.nome.trim() || curto(l.original);

  painel.dataset.modo = 'editar';
  $('#titulo').textContent = 'Personalizar';
  $('#atalho').replaceChildren();

  // Seções que dependem de quais saídas estão marcadas: redesenhadas quando isso muda.
  const autoLista = el('div');
  const perfisLista = el('div');
  const redesenhar = () => { desenharAuto(); desenharPerfis(); };

  // 1. Saídas: mostrar, ícone, nome.
  const ul = el('ul', { className: 'edicao' });
  for (const l of linhas) {
    const marca = el('input', { type: 'checkbox', checked: l.mostrar, title: 'Mostrar no painel', ariaLabel: `Mostrar ${l.original}` });
    const trocaIcone = el('button', { className: 'icone-botao', title: 'Trocar ícone', ariaLabel: 'Trocar ícone' }, icone(l.icone));
    const nome = el('input', { type: 'text', value: l.nome, placeholder: curto(l.original), spellcheck: false, ariaLabel: `Nome de ${l.original}` });
    const li = el('li', { className: l.mostrar ? '' : 'oculta' }, marca, trocaIcone,
      el('div', { className: 'textos' }, nome, el('small', { textContent: l.conectado ? l.original : 'Desconectado' })));
    marca.onchange = () => { l.mostrar = marca.checked; li.classList.toggle('oculta', !l.mostrar); redesenhar(); };
    trocaIcone.onclick = () => {
      l.icone = TIPOS[(TIPOS.indexOf(l.icone) + 1) % TIPOS.length];
      trocaIcone.replaceChildren(icone(l.icone));
    };
    nome.oninput = () => { l.nome = nome.value; };
    nome.onchange = redesenhar;
    ul.append(li);
  }

  // 2. Ao conectar, usar automaticamente.
  function desenharAuto() {
    autoLista.replaceChildren(...linhas.filter((l) => l.mostrar).map((l) =>
      el('label', { className: 'campo' }, el('span', { textContent: rotulo(l) }),
        alternador(l.ao_conectar, `Usar ${rotulo(l)} ao conectar`, (v) => { l.ao_conectar = v; }))));
  }

  // 3. Perfis por programa.
  const sugestoes = el('datalist', { id: 'programas' }, ...abertos.map((p) => el('option', { value: p })));
  function desenharPerfis() {
    const saidas = linhas.filter((l) => l.mostrar);
    const linhasPerfil = perfis.map((p, i) => {
      const prog = el('input', { type: 'text', value: p.programa, placeholder: 'jogo.exe', spellcheck: false, ariaLabel: 'Programa' });
      prog.setAttribute('list', 'programas');
      prog.oninput = () => { p.programa = prog.value; };
      const saida = el('select', { ariaLabel: 'Saída' }, ...saidas.map((l) => el('option', { value: l.procura, textContent: rotulo(l) })));
      if (!saidas.some((l) => l.procura === p.procura)) p.procura = saidas[0]?.procura ?? '';
      saida.value = p.procura;
      saida.onchange = () => { p.procura = saida.value; };
      const tirar = el('button', { className: 'icone-botao', textContent: '', title: 'Remover', ariaLabel: 'Remover programa' });
      tirar.onclick = () => { perfis.splice(i, 1); desenharPerfis(); mostrar(); };
      return el('div', { className: 'perfil' }, prog, saida, tirar);
    });
    const adicionar = el('button', { className: 'link adicionar' }, el('span', { className: 'icone', textContent: '' }), 'Adicionar programa');
    adicionar.onclick = () => {
      perfis.push({ programa: '', procura: saidas[0]?.procura ?? '' });
      desenharPerfis();
      perfisLista.querySelector('.perfil:last-of-type input')?.focus();
      mostrar();
    };
    perfisLista.replaceChildren(...linhasPerfil, adicionar);
  }
  redesenhar();

  // 4. Atalhos.
  const erro = el('p', { className: 'erro', role: 'alert' });
  const gravador = (chave, texto, opcional) => {
    const b = el('button', { className: 'gravador', title: opcional ? 'Clique e pressione as teclas. Delete apaga.' : 'Clique e pressione as teclas' });
    const pinta = () => b.replaceChildren(...(atalhos[chave] ? teclas(atalhos[chave]) : [el('span', { textContent: 'Nenhum' })]));
    const fim = () => { b.onkeydown = null; b.onblur = null; b.classList.remove('gravando'); pinta(); };
    pinta();
    b.onclick = () => {
      b.classList.add('gravando');
      b.replaceChildren(el('span', { textContent: 'Pressione as teclas…' }));
      b.onblur = fim;
      b.onkeydown = (e) => {
        e.preventDefault();
        e.stopPropagation();
        if (e.key === 'Escape') return fim();
        if (opcional && (e.key === 'Delete' || e.key === 'Backspace')) { atalhos[chave] = ''; return fim(); }
        if (['Control', 'Alt', 'Shift', 'Meta', 'AltGraph'].includes(e.key)) return;
        const mods = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', e.metaKey && 'super'].filter(Boolean);
        if (!mods.length && !/^F\d+$/.test(e.code)) {
          erro.textContent = 'Use Ctrl, Alt, Shift ou Win junto com a tecla.';
          return;
        }
        atalhos[chave] = [...mods, e.code].join('+');
        erro.textContent = '';
        fim();
      };
    };
    return el('div', { className: 'campo' }, el('span', { textContent: texto }), b);
  };

  conteudo.replaceChildren(
    el('p', { className: 'secao', textContent: 'Saídas no painel' }), ul,
    el('p', { className: 'secao', textContent: 'Ao conectar, usar automaticamente' }), autoLista,
    el('p', { className: 'secao', textContent: 'Com estes programas abertos, usar' }), perfisLista, sugestoes,
    el('p', { className: 'secao', textContent: 'Aplicativos ocultos' }), ocultosLista,
    el('p', { className: 'secao', textContent: 'Atalhos' }),
    gravador('atalho_painel', 'Abrir o painel', false),
    gravador('atalho_trocar', 'Trocar para a próxima', true),
    erro,
  );
  conteudo.scrollTop = 0;

  const cancelar = el('button', { className: 'botao', textContent: 'Cancelar' });
  const salvar = el('button', { className: 'botao destaque', textContent: 'Salvar' });
  cancelar.onclick = async () => { await invoke('atalhos_retomar'); abrir(); };
  salvar.onclick = async () => {
    const novo = {
      ...atalhos,
      favoritos: linhas.filter((l) => l.mostrar)
        .map((l) => ({ procura: l.procura, nome: rotulo(l), icone: l.icone, ao_conectar: l.ao_conectar })),
      perfis: perfis.filter((p) => p.programa.trim() && p.procura)
        .map((p) => ({ programa: p.programa.trim().toLowerCase(), procura: p.procura })),
      apps_ocultos: ocultos,
    };
    try {
      await invoke('config_salvar', { config: novo });
      abrir();
    } catch (e) {
      await invoke('atalhos_pausar');
      erro.textContent = `${e}. Tente outra combinação.`;
      erro.scrollIntoView({ block: 'nearest' });
    }
  };
  rodape.className = 'acoes';
  rodape.replaceChildren(cancelar, salvar);
  await mostrar();
}

// ---------- Teclado e eventos ----------

document.addEventListener('keydown', (e) => {
  if (modo === 'editar') {
    if (e.key === 'Escape') rodape.querySelector('.botao')?.click();
    return;
  }
  if (e.target.type === 'range') { if (e.key === 'Escape') esconder(); return; }
  const itens = [...conteudo.querySelectorAll('[role=option]')];
  const i = itens.indexOf(document.activeElement);
  if (e.key === 'Escape') esconder();
  else if (e.key === 'Enter' || e.key === ' ') { if (i >= 0) { e.preventDefault(); itens[i].click(); } }
  else if (e.key === 'ArrowDown') { e.preventDefault(); itens[Math.min(i + 1, itens.length - 1)]?.focus(); }
  else if (e.key === 'ArrowUp') { e.preventDefault(); itens[Math.max(i - 1, 0)]?.focus(); }
  else if (/^[1-9]$/.test(e.key)) itens[+e.key - 1]?.click();
});

invoke('destaque').then(({ escuro, claro }) => {
  document.documentElement.style.setProperty('--destaque-escuro', escuro);
  document.documentElement.style.setProperty('--destaque-claro', claro);
});

listen('abrir', abrir);
listen('trocou', avisar);   // atalho de trocar, "ao conectar" ou perfil de programa
listen('volume', avisar);   // rolagem ou botão do meio no ícone da bandeja
listen('mudou', async () => { // saída trocada fora do app: só atualiza se estiver aberto
  if (modo === 'lista' && document.hasFocus()) { await carregar(); desenharLista(); }
});
