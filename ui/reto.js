// Un reto: aviso → juego → resultado. La respuesta la tiene y la corrige Rust.
const cuerpo = $('cuerpo');
let reto, enviado, temporizador, cerrando = false;

// Cambia el contenido con un fundido corto
async function poner(html) {
  clearTimeout(temporizador);
  if (cuerpo.childElementCount) await fundir(cuerpo, 1, 0, 110);
  cuerpo.innerHTML = html;
  fundir(cuerpo, 0, 1, 180);
}

async function cerrar(saltar = false) {
  if (cerrando) return;
  cerrando = true;
  await fundir(document.body, 1, 0, 160);
  invoke('cerrar_reto', { saltar });
}

const intro = {
  calculo: 'Una cuenta, sin calculadora.',
  secuencia: 'Verás unos números por unos segundos. Después los escribes.',
  posiciones: 'Se encienden unas casillas. Después las marcas tú.',
  serie: 'Encuentra la regla y di qué número sigue.',
  palabras: 'Tienes 40 segundos para escribir palabras.',
  orden: 'Unas pistas y una pregunta.',
  recuerdo: 'Hace un rato te pedí que guardaras un dato.',
};

async function iniciar() {
  reto = await invoke('reto_actual');
  if (!reto) return cerrar();
  enviado = false;
  $('nombre').textContent = reto.nombre;
  $('nivel').textContent = reto.repite ? 'Repetición' : `Nivel ${reto.nivel}`;
  if (reto.directo) return jugar();
  await poner(`<div class="centro"><p class="grande largo">Wits up?</p><p class="b-muted">Un reto rápido. ${intro[reto.tipo]}</p></div>
    <div class="acciones"><button class="b-btn" type="button" id="luego">En 10 minutos</button><button class="b-btn is-primary" type="button" id="ya">Empezar</button></div>
    `);
  $('luego').onclick = () => cerrar();
  $('ya').onclick = jugar;
  // Si nadie contesta en dos minutos, se aparta solo y vuelve más tarde
  temporizador = setTimeout(() => cerrar(), 120000);
}

const campo = (etiqueta, numero = true) => `<form class="acciones" id="forma"><input class="b-input" id="valor" aria-label="${etiqueta}" ${numero ? 'inputmode="numeric"' : ''} autocomplete="off" spellcheck="false" maxlength="40"><button class="b-btn is-primary" type="submit">Comprobar</button></form>`;
const opciones = (v) => `<div class="opciones">${v.map((o) => `<button class="b-btn" type="button" data-valor="${esc(o)}">${esc(o)}</button>`).join('')}</div>`;

function activar() {
  const forma = $('forma');
  if (forma) {
    $('valor').focus();
    forma.onsubmit = (e) => {
      e.preventDefault();
      const v = $('valor').value.trim();
      if (v) enviar(v); else $('valor').focus();
    };
  }
  cuerpo.querySelectorAll('[data-valor]').forEach((b) => { b.onclick = () => enviar(b.dataset.valor); });
}

async function jugar() {
  clearTimeout(temporizador);
  const d = reto.datos;
  const grande = (t) => `<p class="grande${t.length > 16 ? ' largo' : ''}">${esc(t)}</p>`;

  if (reto.tipo === 'secuencia') {
    const orden = d.reves ? 'Escríbelos al revés' : 'Escríbelos en el mismo orden';
    await poner(`<div class="centro">${grande(d.texto)}<p class="b-muted">${d.reves ? 'Después los escribirás al revés' : 'Memorízalos'}</p></div>`);
    await invoke('empezar');
    temporizador = setTimeout(async () => {
      await poner(`<div class="centro"><p class="grande largo">${orden}</p></div>${campo(orden)}`);
      activar();
    }, reto.mostrar_ms);
    return;
  }

  if (reto.tipo === 'posiciones') {
    const n = d.casillas.length;
    const celdas = Array.from({ length: d.lado ** 2 }, (_, i) => `<button type="button" aria-label="Fila ${Math.floor(i / d.lado) + 1}, columna ${i % d.lado + 1}" aria-pressed="false" class="${d.casillas.includes(i) ? 'on' : ''}" disabled style="opacity:1"></button>`).join('');
    await poner(`<div class="centro"><div class="rejilla" style="--lado:${d.lado}">${celdas}</div><p class="b-muted" id="pie">Memoriza las ${n}</p></div>
      <div class="acciones"><button class="b-btn is-primary" type="button" id="listo" style="visibility:hidden">Comprobar</button></div>`);
    await invoke('empezar');
    const botones = [...cuerpo.querySelectorAll('.rejilla button')];
    const puestas = () => botones.flatMap((b, i) => (b.classList.contains('on') ? [i] : []));
    temporizador = setTimeout(() => {
      $('pie').textContent = `Marca las ${n}`;
      $('listo').style.visibility = '';
      for (const b of botones) {
        b.classList.remove('on');
        b.disabled = false;
        b.onclick = () => {
          if (!b.classList.contains('on') && puestas().length >= n) return;
          b.setAttribute('aria-pressed', b.classList.toggle('on'));
          const faltan = n - puestas().length;
          $('pie').textContent = faltan ? `Te faltan ${faltan}` : 'Listas. Puedes comprobar';
        };
      }
      $('listo').onclick = () => { if (puestas().length === n) enviar(puestas().join(',')); };
    }, reto.mostrar_ms);
    return;
  }

  if (reto.tipo === 'palabras') {
    await poner(`<div class="centro"><p class="grande">${esc(d.texto)}</p><p>Escribe ${esc(d.regla)}</p><div class="reloj"><i id="tiempo"></i></div><textarea class="b-input" id="lista" aria-label="${esc(d.regla)}" placeholder="Separadas por espacios o comas" spellcheck="false" maxlength="600"></textarea></div>
      <div class="acciones"><button class="b-btn is-primary" type="button" id="listo">Listo</button></div>`);
    await invoke('empezar');
    $('lista').focus();
    $('tiempo').animate({ transform: ['scaleX(1)', 'scaleX(0)'] }, { duration: d.segundos * 1000, fill: 'forwards' });
    const fin = () => enviar($('lista').value);
    $('listo').onclick = fin;
    temporizador = setTimeout(fin, d.segundos * 1000);
    return;
  }

  const html = {
    calculo: () => `<div class="centro">${grande(d.texto)}</div>${campo('Resultado')}`,
    serie: () => `<div class="centro">${grande(d.texto)}<p class="b-muted">¿Qué número sigue?</p></div>${campo('Número que sigue')}`,
    orden: () => `<div class="centro"><div class="pistas">${d.texto.split('. ').map((p) => `<p>${esc(p.replace(/\.$/, ''))}</p>`).join('')}</div><h2>${esc(d.pregunta)}</h2></div>${opciones(d.opciones)}`,
    recuerdo: () => `<div class="centro"><p class="grande largo">${esc(d.pregunta)}</p></div>${d.opciones ? opciones(d.opciones) : campo('Número')}`,
  };
  await poner(html[reto.tipo]());
  await invoke('empezar');
  activar();
}

async function enviar(valor) {
  if (enviado) return;
  enviado = true;
  clearTimeout(temporizador);
  let r;
  try { r = await invoke('responder', { valor }); } catch { return cerrar(); }
  const t = reto.tipo;
  const nivel = reto.repite ? (r.acierto ? 'Fallo superado' : '') : r.nivel > r.antes ? `Subes al nivel ${r.nivel}` : r.nivel < r.antes ? `Bajas al nivel ${r.nivel}` : '';
  let detalle;
  if (t === 'posiciones') detalle = rejilla(reto.datos, valor);
  else if (t === 'palabras') detalle = `<p>${r.contadas} de ${reto.datos.meta} palabras válidas</p>`;
  else detalle = r.acierto ? '' : `<p>Era <strong>${esc(t === 'secuencia' ? r.correcta.split('').join(' ') : r.correcta)}</strong></p>`;
  const sigue = reto.directo && !reto.repite;
  await poner(`<div class="centro">
      <p class="grande largo ${r.acierto ? 'bien' : 'mal'}">${r.acierto ? 'Bien' : 'Esta vez no'}</p>
      ${detalle}
      ${t === 'posiciones' ? '' : `<p class="b-muted">${esc(r.explicacion)}</p>`}
      <p class="b-muted">${decimal(r.segundos)} s${nivel ? ` · ${nivel}` : ''}</p>
      ${r.guarda ? `<div class="guarda"><span class="b-muted">Guárdalo, te lo pregunto más tarde</span><strong>${esc(r.guarda)}</strong></div>` : ''}
    </div>
    <div class="acciones"><button class="b-btn" type="button" id="b1">${sigue ? 'Terminar' : 'Ver mi avance'}</button><button class="b-btn is-primary" type="button" id="b2">${sigue ? 'Otro' : 'Listo'}</button></div>`);
  $('voz').textContent = r.acierto ? 'Bien' : `Esta vez no. ${r.explicacion}`;
  $('b1').onclick = () => { if (!sigue) invoke('ver_avance'); cerrar(); };
  $('b2').onclick = async () => { if (!sigue) return cerrar(); await invoke('otro'); iniciar(); };
  $('b2').focus({ focusVisible: false });
}

$('cerrar').onclick = () => cerrar(true);
addEventListener('keydown', (e) => { if (e.key === 'Escape') cerrar(true); });
addEventListener('contextmenu', (e) => e.preventDefault());
iniciar();
