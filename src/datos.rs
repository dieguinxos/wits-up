//! Historial, niveles y ajustes. El historial solo crece (una línea por reto)
//! y el resto va en estado.json, que se escribe entero y se renombra.
use crate::ejercicios::{self, Pendiente, Reto, AREAS, TIPOS};
use crate::juegos;
use chrono::{Duration, Local, NaiveDate, TimeZone};
use rand::{seq::SliceRandom, Rng};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, collections::HashSet, fs, io::Write, path::PathBuf};

const ESPERA_RECUERDO: i64 = 15 * 60;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub min: u32,
    pub max: u32,
    pub pausado: bool,
    pub apagados: Vec<String>,
}
impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { min: 30, max: 90, pausado: false, apagados: vec![] }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Nivel {
    pub nivel: u8,
    pub seguidos: u8,
}
impl Default for Nivel {
    fn default() -> Self {
        Nivel { nivel: 1, seguidos: 0 }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Estado {
    pub ajustes: Ajustes,
    pub niveles: HashMap<String, Nivel>,
    pub pendiente: Option<Pendiente>,
    pub proximo: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resultado {
    Acierto,
    Fallo,
    Saltado,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Registro {
    pub id: u64,
    pub fecha: i64,
    pub tipo: String,
    pub nivel: u8,
    pub resultado: Resultado,
    pub segundos: f64,
    /// Milisegundos en los juegos con récord; menos es mejor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marca: Option<u32>,
    pub pregunta: String,
    #[serde(default)]
    pub tuya: String,
    /// Se guarda solo al fallar, para poder repetir el mismo reto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reto: Option<Reto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repite: Option<u64>,
}

pub struct Datos {
    dir: PathBuf,
    pub estado: Estado,
    pub historial: Vec<Registro>,
}

fn dia(ts: i64) -> NaiveDate {
    Local.timestamp_opt(ts, 0).single().unwrap_or_else(Local::now).date_naive()
}

fn precision<'a>(it: impl Iterator<Item = &'a Registro>) -> Option<f64> {
    let (n, a) = it.fold((0, 0), |(n, a), r| (n + 1, a + (r.resultado == Resultado::Acierto) as u32));
    (n > 0).then(|| a as f64 / n as f64)
}

impl Datos {
    pub fn abrir(dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&dir)?;
        let ruta = dir.join("estado.json");
        let estado = match fs::read_to_string(&ruta) {
            Ok(t) => serde_json::from_str(&t).unwrap_or_else(|_| {
                // No se pisa un archivo dañado: se aparta por si hay que rescatarlo
                let _ = fs::rename(&ruta, dir.join("estado.dañado.json"));
                Estado::default()
            }),
            Err(_) => Estado::default(),
        };
        let historial = fs::read_to_string(dir.join("historial.jsonl")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        Ok(Datos { dir, estado, historial })
    }

    pub fn guardar(&self) {
        let tmp = self.dir.join("estado.tmp");
        let texto = serde_json::to_string_pretty(&self.estado).unwrap();
        if let Err(e) = fs::write(&tmp, texto).and_then(|_| fs::rename(&tmp, self.dir.join("estado.json"))) {
            eprintln!("No se pudo guardar el estado: {e}");
        }
    }

    pub fn programar(&mut self, ahora: i64) {
        let a = &self.estado.ajustes;
        self.estado.proximo = ahora + rand::thread_rng().gen_range(a.min as i64 * 60..=a.max.max(a.min) as i64 * 60);
        self.guardar();
    }

    pub fn nivel(&self, tipo: &str) -> u8 {
        self.estado.niveles.get(tipo).copied().unwrap_or_default().nivel
    }

    pub fn record(&self, tipo: &str) -> Option<u32> {
        self.historial.iter().filter(|r| r.tipo == tipo).filter_map(|r| r.marca).min()
    }

    fn hechos(&self) -> impl DoubleEndedIterator<Item = &Registro> {
        self.historial.iter().filter(|r| r.resultado != Resultado::Saltado)
    }

    /// Elige el siguiente reto: no repite tipo y da más peso a lo que más cuesta.
    pub fn elegir(&mut self, tipo: Option<&str>, ahora: i64) -> Reto {
        let listo = self.estado.pendiente.as_ref().is_some_and(|p| ahora - p.desde >= ESPERA_RECUERDO);
        if listo && tipo.is_none_or(|t| t == "recuerdo") {
            let mut p = self.estado.pendiente.take().unwrap();
            p.reto.datos["hace"] = json!((ahora - p.desde) / 60);
            return p.reto;
        }
        let mut opciones: Vec<(&str, f64)> = TIPOS
            .iter()
            .filter(|t| t.0 != "recuerdo" && !self.estado.ajustes.apagados.iter().any(|a| a == t.0))
            .map(|t| {
                let p = precision(self.hechos().rev().filter(|r| r.tipo == t.0).take(20)).unwrap_or(0.5);
                (t.0, 1.0 + 2.0 * (1.0 - p))
            })
            .collect();
        // Descansan los recientes: con todo encendido no vuelve uno hasta pasar otros 15
        let mut descansan: Vec<&str> = Vec::new();
        for r in self.historial.iter().rev() {
            if descansan.len() >= opciones.len() / 2 {
                break;
            }
            if opciones.iter().any(|o| o.0 == r.tipo) && !descansan.contains(&r.tipo.as_str()) {
                descansan.push(&r.tipo);
            }
        }
        opciones.retain(|o| !descansan.contains(&o.0));
        let azar = opciones.choose_weighted(&mut rand::thread_rng(), |o| o.1).map(|o| o.0).unwrap_or("calculo");
        let t = tipo.filter(|t| *t != "recuerdo").unwrap_or(azar);
        ejercicios::generar(t, self.nivel(t))
    }

    /// A veces propone un dato para preguntarlo más tarde. No cuenta hasta que
    /// se confirma con `guardar_dato`: nunca se pregunta algo que no se vio.
    pub fn sembrar(&self, ahora: i64) -> Option<Pendiente> {
        if self.estado.pendiente.is_some() || self.estado.ajustes.apagados.iter().any(|a| a == "recuerdo") || !rand::thread_rng().gen_bool(0.4) {
            return None;
        }
        Some(ejercicios::recuerdo(self.nivel("recuerdo"), ahora))
    }

    pub fn guardar_dato(&mut self, dato: Pendiente, ahora: i64) {
        self.estado.pendiente = Some(Pendiente { desde: ahora, ..dato });
        self.guardar();
    }

    /// Guarda el resultado y ajusta el nivel: sube con dos aciertos seguidos y
    /// baja con un fallo. Las repeticiones no lo mueven, porque ya se vio la respuesta.
    pub fn registrar(&mut self, reto: &Reto, resultado: Resultado, tuya: &str, segundos: f64, repite: Option<u64>, ahora: i64) {
        let reg = Registro {
            id: self.historial.last().map_or(1, |r| r.id + 1),
            fecha: ahora,
            tipo: reto.tipo.clone(),
            nivel: reto.nivel,
            resultado,
            segundos: (segundos * 10.0).round() / 10.0,
            marca: juegos::marca(reto, tuya),
            pregunta: reto.pregunta.clone(),
            tuya: tuya.chars().take(300).collect(),
            reto: (resultado == Resultado::Fallo).then(|| reto.clone()),
            repite,
        };
        let linea = serde_json::to_string(&reg).unwrap() + "\n";
        let escrito = fs::OpenOptions::new().create(true).append(true).open(self.dir.join("historial.jsonl")).and_then(|mut f| f.write_all(linea.as_bytes()));
        if let Err(e) = escrito {
            eprintln!("No se pudo guardar el historial: {e}");
        }
        self.historial.push(reg);
        if repite.is_none() {
            let n = self.estado.niveles.entry(reto.tipo.clone()).or_default();
            match resultado {
                Resultado::Acierto if n.seguidos >= 1 => *n = Nivel { nivel: (n.nivel + 1).min(10), seguidos: 0 },
                Resultado::Acierto => n.seguidos += 1,
                Resultado::Fallo => *n = Nivel { nivel: n.nivel.saturating_sub(1).max(1), seguidos: 0 },
                Resultado::Saltado => {}
            }
        }
        self.guardar();
    }

    fn racha(&self, hoy: NaiveDate) -> u32 {
        let dias: HashSet<NaiveDate> = self.hechos().map(|r| dia(r.fecha)).collect();
        // Si hoy todavía no hay ninguno, la racha de ayer sigue viva
        let mut d = if dias.contains(&hoy) { hoy } else { hoy - Duration::days(1) };
        let mut n = 0;
        while dias.contains(&d) {
            n += 1;
            d -= Duration::days(1);
        }
        n
    }

    pub fn resumen(&self, ahora: i64) -> Value {
        let hoy = dia(ahora);
        let hace = |r: &Registro| (hoy - dia(r.fecha)).num_days();
        let dias: Vec<Value> = (0..14)
            .rev()
            .map(|i| {
                let d = hoy - Duration::days(i);
                let cuenta = |q| self.historial.iter().filter(|r| r.resultado == q && dia(r.fecha) == d).count();
                json!({ "fecha": d.to_string(), "aciertos": cuenta(Resultado::Acierto), "fallos": cuenta(Resultado::Fallo) })
            })
            .collect();
        let tipos: Vec<Value> = TIPOS
            .iter()
            .map(|(id, nombre, area, _)| {
                let v: Vec<&Registro> = self.hechos().rev().filter(|r| r.tipo == *id && r.repite.is_none()).collect();
                let ultimos = precision(v.iter().take(10).copied());
                let previos = if v.len() >= 15 { precision(v.iter().skip(10).take(10).copied()) } else { None };
                let t: Vec<f64> = v.iter().take(10).filter(|r| r.resultado == Resultado::Acierto).map(|r| r.segundos).collect();
                json!({ "id": id, "nombre": nombre, "area": area, "nivel": self.nivel(id), "total": v.len(), "precision": ultimos, "antes": previos, "record": self.record(id),
                    "segundos": (!t.is_empty()).then(|| t.iter().sum::<f64>() / t.len() as f64) })
            })
            .collect();
        let areas: Vec<Value> = AREAS
            .iter()
            .map(|(id, nombre)| {
                let v: Vec<&Registro> = self.hechos().rev().filter(|r| r.repite.is_none() && ejercicios::ficha(&r.tipo).2 == *id).collect();
                json!({ "id": id, "nombre": nombre, "total": v.len(), "precision": precision(v.iter().take(20).copied()),
                    "antes": if v.len() >= 30 { precision(v.iter().skip(20).take(20).copied()) } else { None } })
            })
            .collect();
        let superados: HashSet<u64> = self.historial.iter().filter(|r| r.resultado == Resultado::Acierto).filter_map(|r| r.repite).collect();
        let fallos: Vec<Value> = self
            .historial
            .iter()
            .rev()
            .filter(|r| r.resultado == Resultado::Fallo && r.repite.is_none() && !superados.contains(&r.id))
            .take(30)
            .filter_map(|r| {
                let q = r.reto.as_ref()?;
                Some(json!({ "id": r.id, "fecha": r.fecha, "tipo": r.tipo, "nombre": ejercicios::nombre(&r.tipo), "pregunta": r.pregunta, "tuya": r.tuya,
                    "correcta": q.respuesta, "explicacion": q.explicacion, "datos": q.datos }))
            })
            .collect();
        json!({
            "total": self.hechos().count(),
            "precision": precision(self.hechos().filter(|r| hace(r) < 14)),
            "antes": precision(self.hechos().filter(|r| (14..28).contains(&hace(r)))),
            "racha": self.racha(hoy),
            "dias": dias, "areas": areas, "tipos": tipos, "fallos": fallos, "superados": superados.len(),
            "ajustes": self.estado.ajustes,
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn nuevo(n: &str) -> Datos {
        let d = std::env::temp_dir().join(format!("witsup-prueba-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        Datos::abrir(d).unwrap()
    }
    const DIA: i64 = 86400;

    #[test]
    fn sube_con_dos_aciertos_y_baja_con_un_fallo() {
        let mut d = nuevo("nivel");
        let r = ejercicios::generar("serie", 1);
        for esperado in [1, 2, 2, 3] {
            d.registrar(&r, Resultado::Acierto, "", 2.0, None, 0);
            assert_eq!(d.nivel("serie"), esperado);
        }
        d.registrar(&r, Resultado::Saltado, "", 0.0, None, 0);
        assert_eq!(d.nivel("serie"), 3);
        d.registrar(&r, Resultado::Fallo, "x", 2.0, None, 0);
        assert_eq!(d.nivel("serie"), 2);
        for _ in 0..5 {
            d.registrar(&r, Resultado::Fallo, "x", 2.0, None, 0);
        }
        assert_eq!(d.nivel("serie"), 1);
    }

    #[test]
    fn se_recupera_al_abrir_y_los_fallos_se_superan() {
        let mut d = nuevo("abrir");
        let ahora = Local::now().timestamp();
        let r = ejercicios::generar("calculo", 3);
        d.registrar(&r, Resultado::Fallo, "7", 4.0, None, ahora - DIA);
        d.registrar(&r, Resultado::Saltado, "", 0.0, None, ahora);
        let mut d = Datos::abrir(d.dir.clone()).unwrap();
        let s = d.resumen(ahora);
        assert_eq!(s["total"], 1);
        assert_eq!(s["racha"], 1);
        assert_eq!(s["fallos"][0]["correcta"], r.respuesta);
        d.registrar(&r, Resultado::Acierto, &r.respuesta, 3.0, Some(1), ahora);
        let s = d.resumen(ahora);
        assert_eq!(s["fallos"].as_array().unwrap().len(), 0);
        assert_eq!(s["racha"], 2);
        assert_eq!(s["dias"][13]["aciertos"], 1);
        assert_eq!(s["dias"][12]["fallos"], 1);
        assert_eq!(d.nivel("calculo"), 1, "repetir no mueve el nivel");
    }

    #[test]
    fn el_record_es_el_mejor_y_sobrevive_al_reinicio() {
        let mut d = nuevo("record");
        let r = ejercicios::generar("reflejos", 1);
        assert_eq!(d.record("reflejos"), None);
        // Un promedio lento también vale como récord; adelantarse demasiado, no
        for (valor, mejor) in [("0;600,600,600,600,600", 600), ("1;250,250,250,250,250", 250), ("0;300,300,300,300,300", 250), ("3;150,150,150,150,150", 250)] {
            d.registrar(&r, Resultado::Fallo, valor, 1.0, None, 0);
            assert_eq!(d.record("reflejos"), Some(mejor));
        }
        d.registrar(&r, Resultado::Saltado, "", 0.0, None, 0);
        let d = Datos::abrir(d.dir.clone()).unwrap();
        assert_eq!((d.historial.len(), d.record("reflejos")), (5, Some(250)));
        assert_eq!(d.record("serie"), None);
    }

    #[test]
    fn el_recuerdo_espera_su_rato_y_los_apagados_no_salen() {
        let mut d = nuevo("recuerdo");
        let dato = loop {
            if let Some(p) = d.sembrar(0) {
                break p;
            }
        };
        assert_ne!(d.elegir(None, 1_000_000).tipo, "recuerdo", "sin confirmar no se pregunta");
        d.guardar_dato(dato, 1000);
        for _ in 0..50 {
            assert_ne!(d.elegir(None, 1000 + 60).tipo, "recuerdo");
        }
        let r = d.elegir(None, 1000 + ESPERA_RECUERDO);
        assert_eq!((r.tipo.as_str(), r.datos["hace"].as_i64()), ("recuerdo", Some(15)));
        assert!(d.estado.pendiente.is_none());
        d.estado.ajustes.apagados = TIPOS.iter().map(|t| t.0.to_string()).filter(|t| t != "serie").collect();
        assert_eq!(d.elegir(None, 0).tipo, "serie");
    }

    #[test]
    fn no_repite_los_recientes() {
        let mut d = nuevo("variedad");
        let mut salidos: Vec<String> = vec![];
        for i in 0..120 {
            let r = d.elegir(None, 0);
            assert!(!salidos.iter().rev().take(15).any(|t| *t == r.tipo), "{} repetido en {i}", r.tipo);
            salidos.push(r.tipo.clone());
            d.registrar(&r, Resultado::Acierto, "", 1.0, None, 0);
        }
        let distintos: HashSet<_> = salidos.iter().collect();
        assert_eq!(distintos.len(), TIPOS.len() - 1);
    }

    #[test]
    fn el_siguiente_cae_dentro_del_margen() {
        let mut d = nuevo("azar");
        for _ in 0..200 {
            d.programar(0);
            assert!((1800..=5400).contains(&d.estado.proximo));
        }
    }
}
