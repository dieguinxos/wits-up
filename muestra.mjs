// Muestra de las ventanas en el navegador, sin compilar: node muestra.mjs [puerto]
// Hace de Rust con datos de ejemplo; solo trae el juego Reflejos.
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
const ui = path.join(import.meta.dirname, 'ui');
const falso = `{
let record = null, nivel = 1;
const reto = () => ({ tipo: 'reflejos', nombre: 'Reflejos', intro: '', nivel, directo: true, repite: false, record, mostrar_ms: 0,
  datos: { forma: 'reflejos', toques: 5, adelantos: 2, meta: 480 - 20 * nivel, esperas: Array.from({ length: 7 }, () => 1200 + Math.random() * 2600) } });
const hace = {
  reto_actual: reto, empezar() {}, otro() {}, cerrar_reto() { location.reload(); }, ver_avance() {},
  responder({ valor }) {
    const [antes, v] = valor.split(';'), n = v.split(',').filter(Boolean).map(Number);
    const marca = antes > 2 || n.length < 5 ? null : Math.round(n.reduce((a, b) => a + b) / 5), previo = record, a = nivel, meta = 480 - 20 * nivel;
    const acierto = !!marca && (marca <= meta || !!previo && marca < previo);
    if (marca && (!record || marca < record)) record = marca;
    nivel = Math.max(1, nivel + (acierto ? 1 : -1));
    return { acierto, marca, record: previo, antes: a, nivel, segundos: 1, explicacion: 'En este nivel se pide un promedio de ' + meta + ' ms o menos' };
  },
};
window.__TAURI__ = { core: { invoke: async (n, d) => hace[n](d) }, event: { listen() {} } };
}`;
const TIPOS = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.woff2': 'font/woff2' };
http.createServer(async (req, res) => {
  const ruta = new URL(req.url, 'http://x').pathname;
  if (ruta === '/falso.js') return res.writeHead(200, { 'Content-Type': 'text/javascript' }).end(falso);
  const archivo = path.join(ui, ruta === '/' ? 'reto.html' : ruta);
  if (!archivo.startsWith(ui + path.sep)) return res.writeHead(404).end();
  try {
    let c = await readFile(archivo);
    if (archivo.endsWith('.html')) c = String(c).replace('<script src="comun.js">', '<script src="falso.js"></script><script src="comun.js">');
    res.writeHead(200, { 'Content-Type': `${TIPOS[path.extname(archivo)]}; charset=utf-8` }).end(c);
  } catch { res.writeHead(404).end(); }
}).listen(process.argv[2] || 4240, '127.0.0.1');
