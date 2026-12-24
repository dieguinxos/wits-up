//! Wits Up: retos mentales cortos que aparecen al azar. Vive junto al reloj y
//! solo crea una ventana cuando hace falta, para no gastar memoria.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bancos;
mod datos;
mod ejercicios;
mod juegos;
mod pantalla;

use datos::{Ajustes, Datos, Resultado};
use ejercicios::Reto;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt;

const ANCHO: f64 = 400.0;
const ALTO: f64 = 440.0;
const APLAZAR: i64 = 10 * 60;
/// Segundos sin tocar teclado ni ratón para considerar que no hay nadie.
const AUSENTE: u64 = 180;
/// Rato libre que se espera al salir de un juego o volver al PC.
const RESPIRO: Duration = Duration::from_secs(30);

/// Reto que está en pantalla.
struct Actual {
    reto: Reto,
    repite: Option<u64>,
    /// Tipo que se pidió practicar, para que «Otro» siga con el mismo.
    pedido: Option<String>,
    /// Lo pidió el usuario: empieza sin aviso y no toca el horario al azar.
    directo: bool,
    inicio: Option<Instant>,
    resuelto: bool,
    /// Dato propuesto que todavía no se ha confirmado.
    dato: Option<ejercicios::Pendiente>,
}

struct App {
    datos: Mutex<Datos>,
    actual: Mutex<Option<Actual>>,
    pausa: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
}

fn bloquear<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn ahora() -> i64 {
    chrono::Local::now().timestamp()
}
fn aislado() -> Option<PathBuf> {
    std::env::var_os("WITSUP_DATOS").map(PathBuf::from)
}

/// Crear ventanas desde un comando o evento bloquea WebView2: siempre en un hilo.
fn abrir_avance(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        if let Some(v) = app.get_webview_window("avance") {
            let _ = v.unminimize();
            let _ = v.show();
            let _ = v.set_focus();
            return;
        }
        let mut b = WebviewWindowBuilder::new(&app, "avance", WebviewUrl::App("avance.html".into())).title("Wits Up").inner_size(1080.0, 740.0).min_inner_size(900.0, 620.0).decorations(false).shadow(true).center().background_color(tauri::window::Color(18, 18, 18, 255));
        if let Some(d) = aislado() {
            b = b.data_directory(d.join("webview"));
        }
        if let Err(e) = b.build() {
            eprintln!("No se pudo abrir el avance: {e}");
        }
    });
}

/// Pone un reto en pantalla. Si ya hay uno, lo trae al frente y no lo cambia.
fn abrir_reto(app: &AppHandle, tipo: Option<String>, repetir: Option<u64>, directo: bool) {
    let app = app.clone();
    thread::spawn(move || {
        let est = app.state::<App>();
        {
            let mut actual = bloquear(&est.actual);
            if actual.is_some() {
                if let Some(v) = app.get_webview_window("reto") {
                    let _ = v.set_focus();
                }
                return;
            }
            let mut d = bloquear(&est.datos);
            let reto = match repetir {
                Some(id) => match d.historial.iter().find(|r| r.id == id).and_then(|r| r.reto.clone()) {
                    Some(r) => r,
                    None => return,
                },
                None => d.elegir(tipo.as_deref(), ahora()),
            };
            *actual = Some(Actual { reto, repite: repetir, pedido: tipo, directo, inicio: None, resuelto: false, dato: None });
        }
        let mut b = WebviewWindowBuilder::new(&app, "reto", WebviewUrl::App("reto.html".into()))
            .title("Wits Up")
            .inner_size(ANCHO, ALTO)
            .resizable(false)
            .maximizable(false)
            .decorations(false)
            .shadow(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(directo)
            .background_color(tauri::window::Color(30, 30, 30, 255));
        // La posición va antes de crearla: mostrarla después le daría el foco y
        // el aviso no puede quitarle el teclado a lo que se esté escribiendo
        match app.primary_monitor() {
            Ok(Some(m)) if !directo => {
                let (a, e) = (m.work_area(), m.scale_factor());
                let x = (a.position.x as f64 + a.size.width as f64) / e - ANCHO - 20.0;
                let y = (a.position.y as f64 + a.size.height as f64) / e - ALTO - 20.0;
                b = b.position(x, y);
            }
            _ => b = b.center(),
        }
        if let Some(d) = aislado() {
            b = b.data_directory(d.join("webview"));
        }
        if let Err(e) = b.build() {
            eprintln!("No se pudo abrir el reto: {e}");
            *bloquear(&est.actual) = None;
            bloquear(&est.datos).programar(ahora());
        }
    });
}

/// Se llama al destruirse la ventana, se cierre como se cierre.
fn terminar(app: &AppHandle) {
    let est = app.state::<App>();
    let Some(a) = bloquear(&est.actual).take() else { return };
    let mut d = bloquear(&est.datos);
    if !a.resuelto && a.inicio.is_some() {
        d.registrar(&a.reto, Resultado::Saltado, "", 0.0, a.repite, ahora());
    }
    if !a.directo {
        if a.inicio.is_none() && !a.resuelto {
            d.estado.proximo = ahora() + APLAZAR;
            d.guardar();
        } else {
            d.programar(ahora());
        }
    }
    drop(d);
    let _ = app.emit("cambio", ());
}

#[tauri::command]
fn reto_actual(est: State<App>) -> Option<Value> {
    let a = bloquear(&est.actual);
    let a = a.as_ref()?;
    let r = &a.reto;
    Some(json!({ "tipo": r.tipo, "nombre": ejercicios::nombre(&r.tipo), "intro": ejercicios::ficha(&r.tipo).3, "nivel": r.nivel, "datos": r.datos, "mostrar_ms": r.mostrar_ms, "directo": a.directo, "repite": a.repite.is_some(), "record": bloquear(&est.datos).record(&r.tipo) }))
}

#[tauri::command]
fn empezar(est: State<App>) {
    if let Some(a) = bloquear(&est.actual).as_mut() {
        a.inicio.get_or_insert_with(Instant::now);
    }
}

#[tauri::command]
fn responder(app: AppHandle, est: State<App>, valor: String) -> Result<Value, String> {
    let mut actual = bloquear(&est.actual);
    let a = actual.as_mut().filter(|a| !a.resuelto && a.inicio.is_some()).ok_or("Este reto ya terminó")?;
    let s = (a.inicio.unwrap().elapsed().as_secs_f64() - a.reto.mostrar_ms as f64 / 1000.0).max(0.1);
    let mut d = bloquear(&est.datos);
    let (marca, record) = (juegos::marca(&a.reto, &valor), d.record(&a.reto.tipo));
    // Batir el récord siempre cuenta como acierto, aunque no llegue a lo que pide el nivel
    let ok = a.reto.corregir(&valor) || marca.zip(record).is_some_and(|(m, r)| m < r);
    a.resuelto = true;
    let antes = d.nivel(&a.reto.tipo);
    d.registrar(&a.reto, if ok { Resultado::Acierto } else { Resultado::Fallo }, &valor, s, a.repite, ahora());
    a.dato = d.sembrar(ahora());
    let salida = json!({
        "acierto": ok, "correcta": a.reto.respuesta, "explicacion": a.reto.explicacion, "segundos": s, "marca": marca, "record": record,
        "antes": antes, "nivel": d.nivel(&a.reto.tipo), "guarda": a.dato.as_ref().map(|p| &p.frase),
        "contadas": (a.reto.tipo == "palabras").then(|| ejercicios::palabras_validas(&a.reto.datos, &valor)),
    });
    drop(d);
    let _ = app.emit("cambio", ());
    Ok(salida)
}

/// Saltar cuenta como saltado aunque no se haya empezado; aplazar no deja rastro.
#[tauri::command]
fn cerrar_reto(app: AppHandle, est: State<App>, saltar: bool) {
    if saltar {
        if let Some(a) = bloquear(&est.actual).as_mut() {
            a.inicio.get_or_insert_with(Instant::now);
        }
    }
    if let Some(v) = app.get_webview_window("reto") {
        let _ = v.destroy();
    }
}

/// La persona vio el dato y lo aceptó: desde ahora corre la espera.
#[tauri::command]
fn guardar_dato(est: State<App>) {
    if let Some(p) = bloquear(&est.actual).as_mut().and_then(|a| a.dato.take()) {
        bloquear(&est.datos).guardar_dato(p, ahora());
    }
}

/// Cambia el reto por otro sin volver a crear la ventana.
#[tauri::command]
fn otro(est: State<App>) {
    if let Some(a) = bloquear(&est.actual).as_mut().filter(|a| a.resuelto && a.directo) {
        a.reto = bloquear(&est.datos).elegir(a.pedido.as_deref(), ahora());
        (a.repite, a.inicio, a.resuelto, a.dato) = (None, None, false, None);
    }
}

#[tauri::command]
fn ver_avance(app: AppHandle) {
    abrir_avance(&app);
}

#[tauri::command]
fn practicar(app: AppHandle, tipo: Option<String>, repetir: Option<u64>) {
    abrir_reto(&app, tipo, repetir, true);
}

#[tauri::command]
fn resumen(app: AppHandle, est: State<App>) -> Value {
    let mut v = bloquear(&est.datos).resumen(ahora());
    v["inicio"] = json!(app.autolaunch().is_enabled().unwrap_or(false));
    v["tiene_recuerdo"] = json!(bloquear(&est.datos).estado.pendiente.is_some());
    v
}

fn aplicar(app: &AppHandle, nuevos: Ajustes) {
    let est = app.state::<App>();
    let pausado = nuevos.pausado;
    {
        let mut d = bloquear(&est.datos);
        let viejos = std::mem::replace(&mut d.estado.ajustes, nuevos);
        let a = &d.estado.ajustes;
        // Solo se vuelve a sortear si cambió algo del horario
        if (viejos.min, viejos.max, viejos.pausado) != (a.min, a.max, a.pausado) {
            d.programar(ahora());
        } else {
            d.guardar();
        }
    }
    if let Some(m) = bloquear(&est.pausa).as_ref() {
        let _ = m.set_checked(pausado);
    }
    let _ = app.emit("cambio", ());
}

#[tauri::command]
async fn ajustar(app: AppHandle, ajustes: Ajustes) -> Result<(), String> {
    if ajustes.min < 5 || ajustes.max > 480 || ajustes.max < ajustes.min {
        return Err("Ese horario no es válido".into());
    }
    if ejercicios::TIPOS.iter().filter(|t| t.0 != "recuerdo").all(|t| ajustes.apagados.iter().any(|a| a == t.0)) {
        return Err("Deja al menos un ejercicio encendido, además de Recuerdo".into());
    }
    aplicar(&app, ajustes);
    Ok(())
}

#[tauri::command]
fn con_windows(app: AppHandle, activo: bool) -> Result<(), String> {
    let a = app.autolaunch();
    if activo { a.enable() } else { a.disable() }.map_err(|e| e.to_string())
}

/// Duerme casi todo el tiempo. Solo cuando ya toca un reto empieza a mirar si
/// es buen momento: nada a pantalla completa y alguien frente al PC.
fn vigilar(app: AppHandle) {
    let mut libre_desde: Option<Instant> = None;
    loop {
        let est = app.state::<App>();
        let falta = {
            let d = bloquear(&est.datos);
            if d.estado.ajustes.pausado { 60 } else { d.estado.proximo - ahora() }
        };
        if falta > 0 || bloquear(&est.actual).is_some() {
            libre_desde = None;
            thread::sleep(Duration::from_secs(falta.clamp(1, 60).max(5) as u64));
            continue;
        }
        if pantalla::ocupada() || pantalla::segundos_inactivo() > AUSENTE {
            libre_desde = None;
        } else if libre_desde.get_or_insert_with(Instant::now).elapsed() >= RESPIRO {
            abrir_reto(&app, None, None, false);
        }
        thread::sleep(Duration::from_secs(5));
    }
}

fn main() {
    let mut b = tauri::Builder::default();
    if aislado().is_none() {
        b = b.plugin(tauri_plugin_single_instance::init(|app, _, _| abrir_avance(app)));
    }
    b.plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--segundo-plano"])))
        .invoke_handler(tauri::generate_handler![reto_actual, empezar, responder, cerrar_reto, otro, guardar_dato, ver_avance, practicar, resumen, ajustar, con_windows])
        .on_window_event(|v, e| {
            if v.label() == "reto" && matches!(e, WindowEvent::Destroyed) {
                terminar(v.app_handle());
            }
        })
        .setup(|app| {
            let dir = match aislado() {
                Some(d) => d,
                None => app.path().document_dir().or_else(|_| app.path().app_data_dir())?.join("Wits Up"),
            };
            let mut datos = Datos::abrir(dir)?;
            // Si ya se pasó la hora con el programa cerrado, se sortea otra
            if datos.estado.proximo <= ahora() {
                datos.programar(ahora());
            }
            let pausado = datos.estado.ajustes.pausado;
            app.manage(App { datos: Mutex::new(datos), actual: Mutex::new(None), pausa: Mutex::new(None) });

            let h = app.handle();
            let ver = MenuItem::with_id(h, "ver", "Ver mi avance", true, None::<&str>)?;
            let uno = MenuItem::with_id(h, "uno", "Hacer un reto", true, None::<&str>)?;
            let pausa = CheckMenuItem::with_id(h, "pausa", "Pausar los avisos", true, pausado, None::<&str>)?;
            let salir = MenuItem::with_id(h, "salir", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(h, &[&ver, &uno, &pausa, &salir])?;
            *bloquear(&app.state::<App>().pausa) = Some(pausa);
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Wits Up")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "ver" => abrir_avance(app),
                    "uno" => abrir_reto(app, None, None, true),
                    "pausa" => {
                        let mut a = bloquear(&app.state::<App>().datos).estado.ajustes.clone();
                        a.pausado = !a.pausado;
                        aplicar(app, a);
                    }
                    "salir" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        abrir_avance(t.app_handle());
                    }
                })
                .build(app)?;

            if !std::env::args().any(|a| a == "--segundo-plano") {
                abrir_avance(h);
            }
            let h = h.clone();
            thread::spawn(move || vigilar(h));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("No se pudo iniciar Wits Up")
        .run(|_, e| {
            // Cerrar las ventanas no cierra el programa: sigue junto al reloj
            if let tauri::RunEvent::ExitRequested { code: None, api, .. } = e {
                api.prevent_exit();
            }
        });
}
