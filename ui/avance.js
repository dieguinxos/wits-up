// Pantalla de avance: cifras, dos semanas de aciertos y fallos, y qué repasar.
let datos;
const pct = (n) => `${Math.round(n * 100)} %`;
const cuantos = (n, uno, varios) => `${n} ${n === 1 ? uno : varios}`;
// Diferencia en puntos contra el periodo anterior
const cambio = (a, b) => {
  if (a == null || b == null) return '';
  const d = Math.round(a * 100) - Math.round(b * 100);
  return d > 0 ? `<span class="bien">+${d} puntos</span>` : d < 0 ? `<span class="mal">−${-d} puntos</span>` : 'Igual que antes';
};

function cifras(d) {
  $('cifras').innerHTML = `
    <div class="heroe"><strong>${d.precision == null ? '—' : pct(d.precision)}</strong><span class="b-muted">de aciertos en dos semanas${d.antes == null ? '' : ` · ${cambio(d.precision, d.antes)}`}</span></div>
    <div><strong>${d.racha}</strong><span class="b-muted">${d.racha === 1 ? 'día seguido' : 'días seguidos'}</span></div>
    <div><strong>${d.total}</strong><span class="b-muted">${d.total === 1 ? 'reto hecho' : 'retos hechos'}</span></div>
    <div class="leyenda"><span style="--tono:#d9d9d9">Aciertos</span><span style="--tono:#cf3737">Fallos</span></div>`;
}

function grafica({ dias }) {
  const max = Math.max(4, ...dias.map((x) => x.aciertos + x.fallos));
  const barra = (n, c) => (n ? `<i class="${c}" style="height:calc(${(n / max) * 100}% - 2px)"></i>` : '');
  const nombre = (f, o) => new Date(`${f}T12:00`).toLocaleDateString('es', o);
  $('grafica').innerHTML = `<div class="columnas" aria-hidden="true">${dias.map((x, i) => {
    const texto = `${nombre(x.fecha, { weekday: 'long', day: 'numeric' })}: ${x.aciertos + x.fallos ? `${cuantos(x.aciertos, 'acierto', 'aciertos')}, ${cuantos(x.fallos, 'fallo', 'fallos')}` : 'sin retos'}`;
    return `<div data-tip="${esc(texto)}"><span class="pila">${barra(x.fallos, 'f')}${barra(x.aciertos, 'a')}${x.aciertos + x.fallos ? '' : '<i class="cero"></i>'}</span><span>${i === dias.length - 1 ? 'Hoy' : nombre(x.fecha, { day: 'numeric' })}</span></div>`;
  }).join('')}</div>
  <table class="sr"><caption>Aciertos y fallos por día</caption><tr><th>Día</th><th>Aciertos</th><th>Fallos</th></tr>${dias.map((x) => `<tr><td>${x.fecha}</td><td>${x.aciertos}</td><td>${x.fallos}</td></tr>`).join('')}</table>`;
}

// Dos vistas en el mismo panel: las seis áreas y, al abrir una, sus juegos
let abierta = null;
const fila = (x, notas, derecha, clase = '') => `<div class="tipo ${clase}"><div><span class="fila"><strong>${esc(x.nombre)}${x.nivel ? ` <small>Nivel ${x.nivel}</small>` : ''}</strong><span class="b-num">${x.total ? pct(x.precision) : ''}</span></span>
  <span class="b-bar"><i style="--value:${x.precision ?? 0}"></i></span><small>${notas.filter(Boolean).join(' · ')}</small></div>${derecha}</div>`;
const tendencia = (x) => (x.antes != null ? cambio(x.precision, x.antes) : '');

function tipos({ areas, tipos: v, ajustes: a }) {
  const area = areas.find((x) => x.id === abierta);
  $('titulo').textContent = area ? area.nombre : 'Por área';
  $('volver').hidden = !area;
  // Primero lo que más cuesta; lo que aún no se ha hecho, al final
  const peor = (p, q) => (p.precision ?? 2) - (q.precision ?? 2);
  if (area) {
    $('tipos').innerHTML = v.filter((t) => t.area === area.id).sort(peor).map((t) => {
      const apagado = a.apagados.includes(t.id);
      // Recuerdo no se practica: necesita que pase un rato
      const practicar = t.id === 'recuerdo' ? '' : `<button class="b-btn is-small" type="button" data-tipo="${t.id}" aria-label="Practicar ${esc(t.nombre)}">Practicar</button>`;
      return fila(t, [t.total ? '' : 'Todavía sin hacer', tendencia(t), t.record ? `Récord: ${t.record} ms` : t.segundos ? `${decimal(t.segundos)} s de media` : '', t.id === 'recuerdo' ? 'Sale solo' : ''],
        `<div class="mandos">${practicar}<button class="b-icon-btn" type="button" data-apagar="${t.id}" aria-label="${apagado ? 'Volver a incluir' : 'Quitar'} ${esc(t.nombre)}" data-tip="${apagado ? 'No sale al azar. Clic para incluirlo' : 'Sale al azar. Clic para quitarlo'}"><b-icon name="${apagado ? 'ban' : 'check'}"></b-icon></button></div>`, apagado ? 'apagada' : '');
    }).join('');
    return;
  }
  const orden = [...areas].sort(peor);
  const flojo = orden[0].total >= 5 && orden[0].precision < 0.8 ? orden[0].id : null;
  $('tipos').innerHTML = orden.map((x) => {
    const juegos = v.filter((t) => t.area === x.id);
    return fila(x, [x.id === flojo ? 'Lo que más te cuesta' : '', tendencia(x), `${juegos.length} juegos`], `<button class="b-btn is-small" type="button" data-area="${x.id}" aria-label="Ver los juegos de ${esc(x.nombre)}">Ver</button>`);
  }).join('');
}

async function cambiarVista(id) {
  await fundir($('tipos'), 1, 0, 110);
  abierta = id;
  tipos(datos);
  $('tipos').scrollTop = 0;
  fundir($('tipos'), 0, 1, 180);
}

function fallos({ fallos: v, total }) {
  $('fallos').innerHTML = v.length ? v.map((f) => {
    const tuya = f.tuya ? esc(f.tuya) : 'sin respuesta';
    const detalle = f.datos.forma && !['campo', 'opciones'].includes(f.datos.forma) || f.datos.son_fichas ? ''
      : f.tipo === 'posiciones' ? rejilla(f.datos, f.tuya, true)
      : f.tipo === 'palabras' ? `<span class="b-muted">Pusiste: ${tuya}</span>`
      : `<span class="b-muted">Pusiste ${tuya} · Era <span class="bien">${esc(f.correcta)}</span></span>`;
    return `<div class="fallo"><div><strong>${esc(f.pregunta)}</strong>${detalle}<small>${esc(f.nombre)} · ${esc(f.explicacion)}</small></div><button class="b-btn is-small" type="button" data-repetir="${f.id}">Repetir</button></div>`;
  }).join('') : `<p class="vacio">${total ? 'No te queda ningún fallo pendiente.' : 'Cuando falles un reto quedará aquí, con la respuesta y la explicación, para que lo repitas.'}</p>`;
}

function ajustes({ ajustes: a, tipos: v, areas, inicio }) {
  $('ritmos').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', +b.dataset.min === a.min && +b.dataset.max === a.max));
  $('pausado').checked = a.pausado;
  $('inicio').checked = inicio;
  if (!$('cuales').childElementCount) $('cuales').innerHTML = areas.map((x) => `<label class="b-switch"><span class="b-copy"><span>${esc(x.nombre)}</span></span><input type="checkbox" value="${x.id}"></label>`).join('');
  $('cuales').querySelectorAll('input').forEach((i) => { i.checked = v.some((t) => t.area === i.value && !a.apagados.includes(t.id)); });
}

async function pintar() {
  datos = await invoke('resumen');
  $('estado').textContent = datos.ajustes.pausado ? 'Avisos en pausa' : '';
  cifras(datos); grafica(datos); tipos(datos); fallos(datos); ajustes(datos);
}

async function refrescar() {
  await fundir($('todo'), 1, 0, 120);
  await pintar();
  fundir($('todo'), 0, 1, 200);
}

async function guardar(cambios) {
  try {
    await invoke('ajustar', { ajustes: { ...datos.ajustes, ...cambios } });
    $('error').textContent = '';
  } catch (e) {
    $('error').textContent = e;
    ajustes(datos);
    if (!Blast.isShown($('capa'))) Blast.toast({ title: String(e), tone: 'warning' });
  }
}

$('uno').onclick = () => invoke('practicar', {});
$('todo').onclick = (e) => {
  const b = e.target.closest('button');
  if (b?.dataset.area) cambiarVista(b.dataset.area);
  if (b?.dataset.apagar) {
    const id = b.dataset.apagar, v = datos.ajustes.apagados;
    guardar({ apagados: v.includes(id) ? v.filter((x) => x !== id) : [...v, id] });
  }
  if (b?.dataset.tipo) invoke('practicar', { tipo: b.dataset.tipo });
  if (b?.dataset.repetir) invoke('practicar', { repetir: +b.dataset.repetir });
};
$('ajustes').onclick = () => Blast.open($('capa'));
$('cerrar').onclick = () => Blast.close($('capa'));
$('ritmos').onclick = (e) => { const b = e.target.closest('button'); if (b) guardar({ min: +b.dataset.min, max: +b.dataset.max }); };
$('pausado').onchange = (e) => guardar({ pausado: e.target.checked });
$('cuales').onchange = ({ target }) => {
  const suyos = datos.tipos.filter((t) => t.area === target.value).map((t) => t.id);
  const resto = datos.ajustes.apagados.filter((id) => !suyos.includes(id));
  guardar({ apagados: target.checked ? resto : [...resto, ...suyos] });
};
$('volver').onclick = () => cambiarVista(null);
$('inicio').onchange = async (e) => {
  try { await invoke('con_windows', { activo: e.target.checked }); $('error').textContent = ''; }
  catch (x) { $('error').textContent = `No se pudo cambiar: ${x}`; e.target.checked = !e.target.checked; }
};
addEventListener('contextmenu', (e) => e.preventDefault());
// Con los ajustes abiertos se actualiza sin fundido, para que no parpadee detrás
listen('cambio', () => (Blast.isShown($('capa')) ? pintar() : refrescar()));
pintar().then(() => fundir($('todo'), 0, 1, 220));
