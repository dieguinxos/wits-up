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
