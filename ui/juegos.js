// Cómo se dibuja cada forma de juego. Cada función recibe los datos y pinta;
// al terminar llama a enviar(). La corrección siempre la hace Rust.
// Lo que se marca usa aria-checked: blast_ui alterna aria-pressed por su cuenta.
const zona = (centro, pie = '') => `<div class="centro">${centro}</div>${pie}`;
const texto = (t) => (t ? `<p class="grande${t.length > 16 ? ' largo' : ''}${t.length > 44 ? ' frase' : ''}">${esc(t)}</p>` : '');
const apagado = (t) => (t ? `<p class="b-muted" id="pie">${esc(t)}</p>` : '');
const piezas = (v, clase = '') => `<div class="fichas ${clase}">${v.map(pieza).join('')}</div>`;
const boton = (id, t, oculto = false) => `<div class="acciones"><button class="b-btn is-primary" type="button" id="${id}"${oculto ? ' style="visibility:hidden"' : ''}>${t}</button></div>`;
const barra = '<div class="reloj"><i id="tiempo"></i></div>';
const casillas = (lado, dentro, clase = '') => `<div class="rejilla ${clase}" style="--lado:${lado}">${dentro}</div>`;
const luego = (f, ms) => { temporizador = setTimeout(f, ms); };
function contrarreloj(s, fin) {
  $('tiempo').animate({ transform: ['scaleX(1)', 'scaleX(0)'] }, { duration: s * 1000, fill: 'forwards' });
  luego(fin, s * 1000);
}
// Destello corto para decir bien o mal sin mover nada
const destello = (el, bien) => el.animate({ background: [bien ? '#5bc98c' : '#cf3737', getComputedStyle(el).backgroundColor] }, 350);

const formas = {
  async campo(d) {
    const balanzas = (d.balanzas || []).map(([f, t]) => `<p class="balanza">${f.map(pieza).join('<span>+</span>')}<span>= ${t}</span></p>`).join('');
    const arriba = d.fichas ? piezas(d.fichas, d.chicas ? 'chicas' : '') : balanzas ? `<div class="balanzas">${balanzas}</div>` : texto(d.texto);
    const pregunta = d.muestra ? `<p class="muestra">${pieza(d.muestra)}<span>${esc(d.pie)}</span></p>` : apagado(d.pie);
    await poner(zona(arriba + pregunta, campo(d.pie || 'Respuesta', !!d.numero)));
    await invoke('empezar');
    activar();
  },

  async opciones(d) {
    const botones = d.son_fichas ? `<div class="opciones cuatro">${d.opciones.map((f) => `<button class="b-btn" type="button" data-valor="${f}" aria-label="${NOMBRE(f)}">${pieza(f)}</button>`).join('')}</div>` : opciones(d.opciones);
    const lineas = d.lineas ? `<div class="pistas">${d.lineas.map((l) => `<p>${esc(l)}</p>`).join('')}</div>` : '';
    const juego = zona((d.fichas ? piezas(d.fichas) : '') + lineas + texto(d.texto) + apagado(d.pie), botones);
    if (d.previo_fichas) {
      await poner(zona(piezas(d.previo_fichas) + apagado('Memoriza las fichas')));
      await invoke('empezar');
      luego(async () => { await poner(juego); activar(); }, reto.mostrar_ms);
      return;
    }
    await poner(juego);
    await invoke('empezar');
    activar();
  },

  async marcar(d) {
    await poner(zona(`<div class="palabras">${d.previo.map((p) => `<span>${esc(p)}</span>`).join('')}</div>${apagado('Memoriza las palabras')}`));
    await invoke('empezar');
    luego(async () => {
      await poner(zona(`<div class="chips">${d.opciones.map((p) => `<button class="b-btn is-small" type="button" role="checkbox" aria-checked="false" data-chip="${esc(p)}">${esc(p)}</button>`).join('')}</div>${apagado(d.pie)}`, boton('listo', 'Comprobar')));
      const chips = [...cuerpo.querySelectorAll('[data-chip]')];
      const puestos = () => chips.filter((c) => c.getAttribute('aria-checked') === 'true');
      for (const c of chips) c.onclick = () => {
        const on = c.getAttribute('aria-checked') !== 'true';
        if (on && puestos().length >= d.cuantas) return;
        c.setAttribute('aria-checked', on);
        const faltan = d.cuantas - puestos().length;
        $('pie').textContent = faltan ? `Te faltan ${faltan}` : 'Listas. Puedes comprobar';
      };
      $('listo').onclick = () => { if (puestos().length === d.cuantas) enviar(puestos().map((c) => c.dataset.chip).join(',')); };
    }, reto.mostrar_ms);
  },

  async parejas(d) {
    const lado = d.cartas.length <= 6 ? 3 : 4;
    await poner(zona(casillas(lado, d.cartas.map((f, i) => `<button type="button" aria-label="Carta ${i + 1}" disabled style="opacity:1"><span>${pieza(f)}</span></button>`).join(''), 'cartas') + apagado('Memoriza dónde está cada una')));
    await invoke('empezar');
    luego(() => {
      const cartas = [...cuerpo.querySelectorAll('.cartas button')];
      const tapar = (c, si) => { c.classList.toggle('tapada', si); };
      cartas.forEach((c) => { tapar(c, true); c.disabled = false; });
      let abierta = null, fallos = 0, hechas = 0, espera = false;
      const decir = () => { $('pie').textContent = fallos ? `${fallos} de ${d.fallos} fallos permitidos` : `Encuentra las parejas. Puedes fallar ${d.fallos}`; };
      decir();
      cartas.forEach((c, i) => {
        c.onclick = () => {
          if (espera || !c.classList.contains('tapada')) return;
          tapar(c, false);
          if (abierta === null) { abierta = i; return; }
          const j = abierta;
          abierta = null;
          if (d.cartas[i] === d.cartas[j]) {
            hechas += 2;
            if (hechas === cartas.length) { espera = true; luego(() => enviar(String(fallos)), 450); }
            return;
          }
          fallos++;
          espera = true;
          decir();
          if (fallos > d.fallos) { $('pie').textContent = 'Se acabaron los fallos'; cartas.forEach((x) => tapar(x, false)); luego(() => enviar(String(fallos)), 1400); return; }
          luego(() => { tapar(c, true); tapar(cartas[j], true); espera = false; }, 800);
        };
      });
    }, reto.mostrar_ms);
  },

  async simon(d) {
    await poner(zona(casillas(3, Array.from({ length: 9 }, (_, i) => `<button type="button" aria-label="Luz ${i + 1}" disabled style="opacity:1"></button>`).join(''), 'grandes') + apagado('Mira el recorrido')));
    const luces = [...cuerpo.querySelectorAll('.rejilla button')];
    const encender = (b, ms) => { b.classList.add('on'); setTimeout(() => b.classList.remove('on'), ms); };
    await invoke('empezar');
    d.luces.forEach((c, i) => setTimeout(() => luces[c].isConnected && encender(luces[c], 420), 300 + i * 600));
    luego(() => {
      const tocadas = [];
      $('pie').textContent = `Repite las ${d.luces.length} en orden`;
      luces.forEach((b, i) => {
        b.disabled = false;
        b.onclick = () => {
          if (tocadas.length >= d.luces.length) return;
          tocadas.push(i);
          encender(b, 180);
          $('pie').textContent = `${tocadas.length} de ${d.luces.length}`;
          if (tocadas.length === d.luces.length) luego(() => enviar(tocadas.join(',')), 250);
        };
      });
    }, reto.mostrar_ms);
  },

  async colores(d) {
    await poner(zona(`${barra}<p class="b-muted" id="pie"></p><p class="grande tinta" id="palabra"></p>`, `<div class="opciones">${d.nombres.map((n, i) => `<button class="b-btn" type="button" data-color="${i}">${n}</button>`).join('')}</div>`));
    const dadas = [];
    const fin = () => enviar(dadas.join(','));
    const ver = () => {
      const r = d.rondas[dadas.length];
      if (!r) return fin();
      $('pie').textContent = r.lee ? '¿Qué palabra dice?' : '¿De qué color está escrita?';
      $('palabra').textContent = d.nombres[r.palabra];
      $('palabra').style.color = TINTAS[r.tinta];
    };
    cuerpo.querySelectorAll('[data-color]').forEach((b) => {
      b.onclick = () => {
        const r = d.rondas[dadas.length];
        if (!r) return;
        destello(b, +b.dataset.color === (r.lee ? r.palabra : r.tinta));
        dadas.push(b.dataset.color);
        ver();
      };
    });
    await invoke('empezar');
    ver();
    contrarreloj(d.segundos, fin);
  },

  async tablero(d) {
    const celdas = d.celdas.map((c, i) => `<button type="button" data-valor="${i}" aria-label="Fila ${Math.floor(i / d.lado) + 1}, columna ${i % d.lado + 1}${c ? `: ${esc(c)}` : ''}">${i === d.inicio ? '<span class="punto"></span>' : esc(c)}</button>`).join('');
    await poner(zona((d.texto ? `<p class="flechas">${esc(d.texto)}</p>` : '') + casillas(d.lado, celdas, 'letras') + apagado(d.pie)));
    cuerpo.querySelector('.rejilla').style.setProperty('--celda', `${Math.min(48, Math.floor((d.texto ? 200 : 270) / d.lado) - 5)}px`);
    await invoke('empezar');
    activar();
  },

  async numeros(d) {
    const total = d.celdas.length;
    await poner(zona(barra + casillas(d.lado, d.celdas.map((n) => `<button type="button">${n}</button>`).join(''), 'letras') + apagado(d.pie)));
    let hechos = 0;
    cuerpo.querySelectorAll('.rejilla button').forEach((b) => {
      b.onclick = () => {
        const toca = d.baja ? total - hechos : hechos + 1;
        if (+b.textContent !== toca) { if (!b.disabled) destello(b, false); return; }
        hechos++;
        b.disabled = true;
        if (hechos === total) enviar(String(hechos));
      };
    });
    await invoke('empezar');
    contrarreloj(d.segundos, () => enviar(String(hechos)));
  },

  async frena(d) {
    await poner(zona(`<div class="regla"><p>${pieza(d.si)}<span>Toca</span></p><p>${pieza(d.no)}<span>No toques</span></p></div><button class="senal" type="button" id="senal" aria-label="Señal"></button><p class="b-muted" id="pie">Haz clic o usa la barra espaciadora</p>`));
    const s = $('senal'), dadas = [];
    let tocada = false, abierta = false;
    const tocar = () => {
      if (!abierta || tocada) return;
      tocada = true;
      destello(s, d.senales[dadas.length] === 1);
    };
    s.onpointerdown = tocar;
    s.onkeydown = (e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); if (!e.repeat) tocar(); } };
    s.focus({ focusVisible: false });
    await invoke('empezar');
    const ronda = () => {
      if (dadas.length === d.senales.length) return enviar(dadas.join(','));
      tocada = false;
      abierta = true;
      s.innerHTML = pieza(d.senales[dadas.length] ? d.si : d.no);
      luego(() => {
        abierta = false;
        dadas.push(tocada ? 1 : 0);
        s.innerHTML = '';
        luego(ronda, 260);
      }, d.ms);
    };
    luego(ronda, 1300);
  },

  // Mide desde que el verde se pinta hasta el toque, con la hora del propio evento
  async reflejos(d) {
    await poner(zona(`<p>${reto.record ? `Tu récord: <strong>${reto.record} ms</strong>` : 'Vas por tu primer récord'}</p><button class="senal ancha" type="button" id="senal"></button><p class="b-muted" id="pie">Haz clic o usa la barra espaciadora</p>`));
    const s = $('senal'), tiempos = [];
    let estado = 'quieta', verde = 0, ronda = 0, antes = 0;
    const ver = (e, t) => { estado = e; s.dataset.estado = e; s.textContent = t; };
    const seguir = (ms) => luego(tiempos.length === d.toques || antes > d.adelantos ? () => enviar(`${antes};${tiempos.join(',')}`) : esperar, ms);
    const anotar = (ms) => {
      clearTimeout(temporizador);
      tiempos.push(ms);
      ver('quieta', `${ms} ms`);
      $('pie').textContent = `${tiempos.length} de ${d.toques}`;
      seguir(850);
    };
    const esperar = () => {
      ver('espera', 'Espera…');
      luego(() => requestAnimationFrame(() => {
        if (estado !== 'espera') return;
        ver('ya', '¡Ya!');
        verde = performance.now();
        luego(() => anotar(1500), 1500);
      }), d.esperas[ronda++]);
    };
    const tocar = (e) => {
      const ms = Math.round(e.timeStamp - verde);
      if (estado === 'ya' && ms >= 100) return anotar(Math.min(ms, 1500));
      if (estado !== 'ya' && estado !== 'espera') return;
      clearTimeout(temporizador);
      antes++;
      ver('antes', 'Muy pronto');
      const quedan = d.adelantos - antes;
      $('pie').textContent = quedan > 0 ? 'Puedes adelantarte una vez más' : quedan === 0 ? 'Si te adelantas otra vez, pierdes' : 'Te adelantaste demasiado';
      seguir(1300);
    };
    s.onpointerdown = tocar;
    s.onkeydown = (e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); if (!e.repeat) tocar(e); } };
    s.focus({ focusVisible: false });
    await invoke('empezar');
    ver('quieta', 'Prepárate');
    luego(esperar, 1100);
  },

  async objetivo(d) {
    await poner(zona(`<p class="b-muted">Elige números que sumen</p><p class="grande">${d.total}</p><div class="chips grandes">${d.numeros.map((n) => `<button class="b-btn" type="button" role="checkbox" aria-checked="false">${n}</button>`).join('')}</div>`, boton('listo', 'Comprobar')));
    const chips = [...cuerpo.querySelectorAll('.chips button')];
    for (const c of chips) c.onclick = () => c.setAttribute('aria-checked', c.getAttribute('aria-checked') !== 'true');
    // No se enseña cuánto llevas: sumarlo es parte del juego
    $('listo').onclick = () => { const v = chips.flatMap((c, i) => (c.getAttribute('aria-checked') === 'true' ? [i] : [])); if (v.length) enviar(v.join(',')); };
    await invoke('empezar');
  },

  async sudoku(d) {
    const celdas = d.celdas.map((n, i) => `<button type="button" class="${n ? 'fija' : ''}${[1, 5, 9, 13].includes(i) ? ' der' : ''}${i >= 4 && i < 8 ? ' aba' : ''}" aria-label="Fila ${Math.floor(i / 4) + 1}, columna ${i % 4 + 1}"${n ? ' tabindex="-1"' : ''}>${n || ''}</button>`).join('');
    await poner(zona(casillas(4, celdas, 'letras sudoku') + apagado('Del 1 al 4, sin repetir en fila, columna ni bloque. Cada clic cambia el número'), boton('listo', 'Comprobar')));
    const b = [...cuerpo.querySelectorAll('.rejilla button')];
    b.forEach((c, i) => {
      if (d.celdas[i]) return;
      c.onclick = () => { c.textContent = (+c.textContent + 1) % 5 || ''; };
      c.onkeydown = (e) => { if (/^[1-4]$/.test(e.key)) c.textContent = e.key; if (e.key === 'Backspace') c.textContent = ''; };
    });
    $('listo').onclick = () => { if (b.every((c) => c.textContent)) enviar(b.map((c) => c.textContent).join('')); else $('pie').textContent = 'Todavía hay casillas vacías'; };
    await invoke('empezar');
  },

  async figuras(d) {
    const botones = d.opciones.map((f, i) => `<button class="b-btn" type="button" data-valor="${i}" aria-label="Figura ${i + 1}">${figura(f, d.lado)}</button>`).join('');
    await poner(zona(`<div class="modelo">${figura(d.figura, d.lado)}</div>${apagado(d.pie)}`, `<div class="opciones figuras" style="--cuadro:${d.lado > 4 ? 10 : 12}px">${botones}</div>`));
    await invoke('empezar');
    activar();
  },
};
const NOMBRE = (f) => { const [a, b] = f.split('-'); return `${TRAZOS[a][0]} ${NOMBRES_COLOR[b]}`; };

// Lo que se enseña al fallar cuando la respuesta no es un texto
const soluciones = {
  figuras: (d, r) => `<div class="modelo">${figura(d.opciones[r], d.lado)}</div>`,
  opciones: (d, r) => (d.son_fichas ? pieza(r) : null),
  sudoku: (d, r) => casillas(4, [...r].map((n, i) => `<i class="${d.celdas[i] ? '' : 'puesta'}">${n}</i>`).join(''), 'resuelto'),
};
// Juegos cuya respuesta en bruto no le dice nada a una persona
const SIN_TEXTO = ['parejas', 'simon', 'marcar', 'colores', 'tablero', 'numeros', 'frena', 'reflejos', 'objetivo'];
