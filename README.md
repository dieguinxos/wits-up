# Wits Up

Ejercicios mentales cortos que aparecen al azar en la pantalla, para que la cabeza no se oxide. Para Windows y Linux, gratis y sin cuentas.

- **32 juegos en seis áreas:** memoria, atención, lenguaje, números, lógica y espacio. Van rotando para no repetir los recientes.
- **Se ajusta a ti:** sube de nivel con dos aciertos seguidos, baja con un fallo, y lo que más te cuesta sale más seguido.
- **Récords:** en Reflejos se guarda tu mejor promedio, y al jugar ves cuál tienes que batir.
- **Tu avance:** aciertos y fallos por día, nivel y tendencia de cada ejercicio, y los fallos con su explicación para repetirlos.
- **No molesta:** espera si hay algo a pantalla completa o si no estás frente al PC, y no te quita el teclado al aparecer.
- **Liviano:** en espera es solo un proceso junto al reloj; la ventana se crea al usarla y se destruye al cerrarla.

## Instalar

Descarga desde *Releases*:

- **Windows:** el archivo `.exe`. Se instala para tu usuario, sin permisos de administrador.
- **Linux:** el `.deb` en Debian o Ubuntu (`sudo apt install ./archivo.deb`), o el `.AppImage` en las demás: márcalo como ejecutable y ábrelo.

En Linux con Wayland no siempre se puede saber si hay un juego a pantalla completa. En GNOME el icono junto al reloj necesita la extensión AppIndicator; sin ella, abre el programa otra vez para ver tu avance.

Tus resultados se guardan solo en tu equipo, en `Documentos/Wits Up`.

## Desarrollo

```sh
cargo test
npx @tauri-apps/cli@2 build
```

Con `WITSUP_DATOS=<carpeta>` usa datos aparte, para pruebas.

- `src/ejercicios.rs`: genera y corrige los retos.
- `src/juegos.rs` y `src/bancos.rs`: los juegos por área y sus palabras.
- `src/datos.rs`: historial, niveles y estadísticas.
- `src/pantalla.rs`: pantalla completa e inactividad en cada sistema.
- `ui/`: las dos ventanas. `ui/blast` es una copia de blast_ui.

Tipografías Inter y Montserrat, con licencia SIL Open Font License.
