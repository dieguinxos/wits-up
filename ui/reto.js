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

async function iniciar() {
  reto = await invoke('reto_actual');
  if (!reto) return cerrar();
  enviado = false;
  $('voz').textContent = '';
  $('nombre').textContent = reto.nombre;
  $('nivel').textContent = reto.repite ? 'Repetición' : `Nivel ${reto.nivel}`;
  if (reto.directo) return jugar();
  await poner(`<div class="centro"><p class="grande largo">Wits up?</p><p class="b-muted">Un reto rápido. ${esc(reto.intro)}</p></div>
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
  if (formas[d.forma]) return formas[d.forma](d);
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
    recuerdo: () => `<div class="centro">${d.hace ? `<p class="b-muted">Lo memorizaste hace ${d.hace < 90 ? `${d.hace} minutos` : d.hace < 2880 ? `${Math.round(d.hace / 60)} horas` : `${Math.round(d.hace / 1440)} días`}</p>` : ''}<p class="grande largo">${esc(d.pregunta)}</p></div>${d.opciones ? opciones(d.opciones) : campo('Número')}`,
  };
  await poner(html[reto.tipo]());
  await invoke('empezar');
  activar();
}

// Enseña el dato y espera la decisión. Si se cierra o se rechaza, no se pregunta nunca
function presentar(dato) {
  return new Promise(async (ok) => {
    $('nombre').textContent = 'Recuerdo';
    $('nivel').textContent = '';
    await poner(`<div class="centro"><p class="b-muted">Memoriza esto. Te lo pregunto en un rato</p><p class="grande largo">${esc(dato)}</p></div>
      <div class="acciones"><button class="b-btn" type="button" id="paso">Ahora no</button><button class="b-btn is-primary" type="button" id="guardo">Ya lo memoricé</button></div>`);
    $('voz').textContent = `Memoriza esto: ${dato}`;
    $('paso').onclick = () => ok();
    $('guardo').onclick = async () => { await invoke('guardar_dato'); ok(); };
  });
}

async function enviar(valor) {
  if (enviado) return;
  enviado = true;
  clearTimeout(temporizador);
  let r;
  try { r = await invoke('responder', { valor }); } catch { return cerrar(); }
  const t = reto.tipo;
  const nivel = reto.repite ? (r.acierto ? 'Fallo superado' : '') : r.nivel > r.antes ? `Subes al nivel ${r.nivel}` : r.nivel < r.antes ? `Bajas al nivel ${r.nivel}` : '';
  const f = reto.datos.forma;
  let detalle;
  if (t === 'posiciones') detalle = rejilla(reto.datos, valor);
  else if (t === 'palabras') detalle = `<p>${r.contadas} de ${reto.datos.meta} palabras válidas</p>`;
  else if (!r.acierto && soluciones[f]?.(reto.datos, r.correcta)) detalle = soluciones[f](reto.datos, r.correcta);
  else detalle = r.acierto || SIN_TEXTO.includes(f) ? '' : `<p>Era <strong>${esc(t === 'secuencia' ? r.correcta.split('').join(' ') : r.correcta)}</strong></p>`;
  const sigue = reto.directo && !reto.repite;
  const conRecord = f === 'reflejos', bate = r.marca && (!r.record || r.marca < r.record);
  const titulo = bate ? 'Nuevo récord' : r.acierto ? 'Bien' : 'Esta vez no';
  if (conRecord) detalle = r.marca ? `<p class="marca">${r.marca} <small>ms</small></p><p class="b-muted">${!r.record ? 'Es tu primera marca' : bate ? `Antes: ${r.record} ms` : `Tu récord: ${r.record} ms`}</p>` : '<p>Te adelantaste demasiadas veces</p>';
  const pie = [conRecord ? '' : `${decimal(r.segundos)} s`, nivel].filter(Boolean).join(' · ');
  await poner(`<div class="centro">
      <p class="grande largo ${r.acierto || bate ? 'bien' : 'mal'}">${titulo}</p>
      ${detalle}
      ${t === 'posiciones' || (f === 'sudoku' && !r.acierto) || (conRecord && (r.acierto || !r.marca)) ? '' : `<p class="b-muted">${esc(r.explicacion)}</p>`}
      ${pie ? `<p class="b-muted">${pie}</p>` : ''}
    </div>
    <div class="acciones"><button class="b-btn" type="button" id="b1">${sigue ? 'Terminar' : 'Ver mi avance'}</button><button class="b-btn is-primary" type="button" id="b2">${sigue ? 'Otro' : 'Listo'}</button></div>`);
  $('voz').textContent = conRecord ? `${titulo}. ${r.marca ? `${r.marca} milisegundos` : 'Te adelantaste'}` : r.acierto ? 'Bien' : `Esta vez no. ${r.explicacion}`;
  // El dato para más tarde va solo en su pantalla: junto al resultado no se veía
  const seguir = (f) => async () => { if (r.guarda) await presentar(r.guarda); f(); };
  $('b1').onclick = seguir(() => { if (!sigue) invoke('ver_avance'); cerrar(); });
  $('b2').onclick = seguir(async () => { if (!sigue) return cerrar(); await invoke('otro'); iniciar(); });
  $('b2').focus({ focusVisible: false });
}

$('cerrar').onclick = () => cerrar(true);
addEventListener('keydown', (e) => { if (e.key === 'Escape') cerrar(true); });
addEventListener('contextmenu', (e) => e.preventDefault());
iniciar();
