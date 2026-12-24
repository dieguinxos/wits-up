// Lo que comparten la ventana del reto y la de avance.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const quieto = matchMedia('(prefers-reduced-motion: reduce)');
const fundir = (el, a, b, ms) => el.animate({ opacity: [a, b] }, { duration: quieto.matches ? 1 : ms, easing: 'cubic-bezier(.4,0,.2,1)', fill: 'forwards' }).finished;
const decimal = (n) => n.toLocaleString('es', { maximumFractionDigits: 1 });
const numeros = (s) => String(s || '').split(',').filter(Boolean).map(Number);

// Casillas buenas en blanco; las que se marcaron sin serlo, en rojo con una equis
function rejilla({ lado, casillas }, tuya, mini = false) {
  const marcadas = numeros(tuya);
  const celdas = Array.from({ length: lado * lado }, (_, i) => {
    const buena = casillas.includes(i), puesta = marcadas.includes(i);
    return `<i class="${buena ? 'on' : puesta ? 'sobra' : ''}">${puesta ? `<b-icon name="${buena ? 'check' : 'close'}"></b-icon>` : ''}</i>`;
  }).join('');
  const aciertos = casillas.filter((c) => marcadas.includes(c)).length;
  return `<div class="rejilla${mini ? ' mini' : ''}" style="--lado:${lado}" role="img" aria-label="Acertaste ${aciertos} de ${casillas.length} casillas">${celdas}</div>`;
}

// Fichas dibujadas: «forma-color». Con color x sale en gris, para «cualquier color»
const TINTAS = ['#ff5a5a', '#4da3ff', '#5bc98c', '#ffd24d'];
const NOMBRES_COLOR = ['rojo', 'azul', 'verde', 'amarillo'];
const TRAZOS = [
  ['círculo', '<circle cx="12" cy="12" r="9"/>'],
  ['cuadrado', '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/>'],
  ['triángulo', '<path d="M12 3 22 20.5H2z"/>'],
  ['estrella', '<path d="m12 1.8 3.1 6.6 7.2.9-5.3 5 1.4 7.1L12 17.900l-6.400 3.500 1.400-7.100-5.300-5 7.200-.900z"/>'],
  ['rombo', '<path d="M12 1.500 20.500 12 12 22.500 3.500 12z"/>'],
  ['corazón', '<path d="M12 21.500C5 16 2 12.500 2 8.500A5.300 5.300 0 0 1 12 6a5.300 5.300 0 0 1 10 2.500c0 4-3 7.500-10 13z"/>'],
  ['cruz', '<path d="M8.500 2.500h7v6h6v7h-6v6h-7v-6h-6v-7h6z"/>'],
  ['luna', '<path d="M20.500 15.500A9.500 9.500 0 1 1 10 2.500a7.500 7.500 0 0 0 10.500 13z"/>'],
];
const pieza = (f) => {
  const [a, b] = f.split('-');
  return `<svg class="pieza" viewBox="0 0 24 24" fill="${TINTAS[b] ?? '#b5b5b5'}" role="img" aria-label="${TRAZOS[a][0]}${TINTAS[b] ? ` ${NOMBRES_COLOR[b]}` : ''}">${TRAZOS[a][1]}</svg>`;
};
const figura = (celdas, lado) => `<span class="figura" style="--lado:${lado}">${Array.from({ length: lado * lado }, (_, i) => `<i class="${celdas.includes(i) ? 'on' : ''}"></i>`).join('')}</span>`;
