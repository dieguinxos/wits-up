//! Generación y corrección de ejercicios. Todo sale de números al azar y del
//! nivel (1 a 10); la respuesta nunca viaja a la interfaz antes de contestar.
use rand::{rngs::ThreadRng, seq::SliceRandom, Rng};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const AREAS: [(&str, &str); 6] = [("memoria", "Memoria"), ("atencion", "Atención"), ("lenguaje", "Lenguaje"), ("numeros", "Números"), ("logica", "Lógica"), ("espacio", "Espacio")];

/// (id, nombre, área, qué hay que hacer)
pub const TIPOS: [(&str, &str, &str, &str); 32] = [
    ("secuencia", "Secuencia", "memoria", "Verás unos números por unos segundos. Después los escribes."),
    ("posiciones", "Posiciones", "memoria", "Se encienden unas casillas. Después las marcas tú."),
    ("parejas", "Parejas", "memoria", "Verás las cartas un momento. Después encuentra las parejas."),
    ("simon", "Recorrido", "memoria", "Unas luces se encienden en orden. Repítelo."),
    ("falta", "La que falta", "memoria", "Mira bien las fichas: una va a desaparecer."),
    ("lista", "Lista de palabras", "memoria", "Memoriza unas palabras y después reconócelas."),
    ("recuerdo", "Recuerdo", "memoria", "Hace un rato guardaste un dato. A ver si lo recuerdas."),
    ("colores", "Colores cruzados", "atencion", "Di el color de la tinta, no lo que está escrito."),
    ("intruso", "El intruso", "atencion", "Hay una distinta entre muchas iguales."),
    ("contar", "Contar", "atencion", "Cuenta solo las fichas que te piden."),
    ("numeros", "Números en orden", "atencion", "Toca los números en orden contra el reloj."),
    ("frena", "Frena", "atencion", "Toca rápido, pero no cuando salga la señal equivocada."),
    ("reflejos", "Reflejos", "atencion", "Toca apenas se ponga verde. A ver si bates tu récord."),
    ("palabras", "Palabras", "lenguaje", "Tienes 40 segundos para escribir palabras."),
    ("anagrama", "Letras revueltas", "lenguaje", "Ordena las letras y forma una palabra."),
    ("vocales", "Sin vocales", "lenguaje", "Adivina la palabra a la que le faltan las vocales."),
    ("significado", "Significados", "lenguaje", "Busca la palabra que significa lo mismo o lo contrario."),
    ("analogia", "Analogías", "lenguaje", "Encuentra la relación entre dos palabras y repítela."),
    ("sobra", "La que sobra", "lenguaje", "Una palabra no va con las demás."),
    ("calculo", "Cálculo", "numeros", "Una cuenta, sin calculadora."),
    ("compara", "¿Cuál es mayor?", "numeros", "Compara dos cuentas a ojo."),
    ("signos", "Signos perdidos", "numeros", "A la cuenta le faltan los signos."),
    ("objetivo", "Suma exacta", "numeros", "Elige los números que suman justo lo que se pide."),
    ("reloj", "Reloj", "numeros", "Suma y resta horas de cabeza."),
    ("orden", "Orden lógico", "logica", "Unas pistas y una pregunta."),
    ("serie", "Serie", "logica", "Encuentra la regla y di qué número sigue."),
    ("balanza", "Fichas con valor", "logica", "Averigua cuánto vale cada ficha."),
    ("culpable", "¿Quién fue?", "logica", "Alguien miente. Descubre quién fue."),
    ("sudoku", "Mini sudoku", "logica", "Un sudoku pequeño, del 1 al 4."),
    ("rotacion", "Figura girada", "espacio", "Encuentra la misma figura, solo girada."),
    ("reflejo", "Espejo", "espacio", "Imagina cómo se ve la figura en un espejo."),
    ("camino", "Camino", "espacio", "Sigue las flechas con la mente."),
];

pub fn ficha(tipo: &str) -> &'static (&'static str, &'static str, &'static str, &'static str) {
    TIPOS.iter().find(|t| t.0 == tipo).unwrap_or(&TIPOS[0])
}
pub fn nombre(tipo: &str) -> &'static str {
    ficha(tipo).1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reto {
    pub tipo: String,
    pub nivel: u8,
    /// Resumen de una línea para la lista de fallos.
    pub pregunta: String,
    /// Lo que necesita la interfaz para dibujarlo.
    pub datos: Value,
    pub respuesta: String,
    pub explicacion: String,
    /// Tiempo que se enseña lo que hay que memorizar; no cuenta como respuesta.
    pub mostrar_ms: u64,
}

/// Dato que se enseña ahora y se pregunta un rato después.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pendiente {
    pub frase: String,
    pub desde: i64,
    pub reto: Reto,
}

/// Minúsculas, sin tildes y con espacios simples. La ñ se conserva.
pub fn normal(s: &str) -> String {
    let s: String = s
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            '−' => '-',
            c => c,
        })
        .collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Palabras distintas que cumplen la regla del reto de palabras.
pub fn palabras_validas(datos: &Value, texto: &str) -> usize {
    let letra = datos["letra"].as_str().unwrap_or("");
    let fin = datos["fin"].as_str().unwrap_or("");
    let minimo = datos["minimo"].as_u64().unwrap_or(3) as usize;
    let mut v: Vec<String> = normal(texto)
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| p.chars().count() >= minimo && p.starts_with(letra) && p.ends_with(fin))
        .map(String::from)
        .collect();
    v.sort();
    v.dedup();
    v.len()
}

impl Reto {
    pub fn nuevo(tipo: &str, nivel: u8, pregunta: String, datos: Value, respuesta: impl ToString, explicacion: String) -> Self {
        Reto { tipo: tipo.into(), nivel, pregunta, datos, respuesta: respuesta.to_string(), explicacion, mostrar_ms: 0 }
    }

    pub fn mostrando(mut self, ms: u64) -> Self {
        self.mostrar_ms = ms;
        self
    }

    pub fn corregir(&self, valor: &str) -> bool {
        if let Some(ok) = crate::juegos::corregir(self, valor) {
            return ok;
        }
        match self.tipo.as_str() {
            "palabras" => palabras_validas(&self.datos, valor) >= self.datos["meta"].as_u64().unwrap_or(1) as usize,
            "secuencia" => valor.chars().filter(char::is_ascii_digit).collect::<String>() == self.respuesta,
            "posiciones" => casillas(valor) == casillas(&self.respuesta),
            "calculo" | "serie" => normal(valor).replace(' ', "").parse::<i64>().ok() == self.respuesta.parse().ok(),
            _ => normal(valor) == normal(&self.respuesta),
        }
    }
}

fn casillas(s: &str) -> Vec<u32> {
    let mut v: Vec<u32> = s.split(',').filter_map(|n| n.trim().parse().ok()).collect();
    v.sort();
    v.dedup();
    v
}

pub fn generar(tipo: &str, nivel: u8) -> Reto {
    let r = &mut rand::thread_rng();
    let n = nivel.clamp(1, 10);
    if let Some(reto) = crate::juegos::generar(r, tipo, n) {
        return reto;
    }
    match tipo {
        "secuencia" => secuencia(r, n),
        "posiciones" => posiciones(r, n),
        "serie" => serie(r, n),
        "palabras" => palabras(r, n),
        "orden" => orden(r, n),
        _ => calculo(r, n),
    }
}

fn calculo(r: &mut ThreadRng, n: u8) -> Reto {
    let (texto, res, exp) = match n {
        1..=2 => {
            let tope = if n == 1 { 20 } else { 60 };
            let (a, b) = (r.gen_range(6..=tope), r.gen_range(4..=tope));
            if r.gen() {
                (format!("{a} + {b}"), a + b, format!("{a} + {b} = {}", a + b))
            } else {
                let (a, b) = (a.max(b), a.min(b));
                (format!("{a} − {b}"), a - b, format!("{a} − {b} = {}", a - b))
            }
        }
        3..=4 => {
            let t = n as i64 * 20;
            let (a, b) = (r.gen_range(20..=t), r.gen_range(11..=t));
            let c = r.gen_range(6..(a + b).min(60));
            (format!("{a} + {b} − {c}"), a + b - c, format!("{a} + {b} = {}; menos {c} = {}", a + b, a + b - c))
        }
        5..=6 => {
            let (a, b, c) = (r.gen_range(4..=12), r.gen_range(3..=if n == 5 { 9 } else { 12 }), r.gen_range(6..=40));
            (format!("{a} × {b} + {c}"), a * b + c, format!("{a} × {b} = {}; más {c} = {}", a * b, a * b + c))
        }
        7..=8 => {
            let (a, b, c) = (r.gen_range(13..=if n == 7 { 19 } else { 39 }), r.gen_range(4..=9), r.gen_range(11..=49));
            (format!("{a} × {b} − {c}"), a * b - c, format!("{a} × {b} = {}; menos {c} = {}", a * b, a * b - c))
        }
        _ => {
            if r.gen() {
                let p = *[15, 20, 25, 30, 40, 60, 75].choose(r).unwrap();
                let a = r.gen_range(4..=if n == 9 { 20 } else { 45 }) * 20;
                (format!("{p} % de {a}"), a * p / 100, format!("El 10 % de {a} es {}; de ahí sale {}", a / 10, a * p / 100))
            } else {
                let (a, b, c, d) = (r.gen_range(12..=if n == 9 { 19 } else { 29 }), r.gen_range(3..=9), r.gen_range(6..=15), r.gen_range(4..=9));
                (format!("{a} × {b} + {c} × {d}"), a * b + c * d, format!("{} + {} = {}", a * b, c * d, a * b + c * d))
            }
        }
    };
    Reto::nuevo("calculo", n, texto.clone(), json!({ "texto": texto }), res, exp)
}

fn secuencia(r: &mut ThreadRng, n: u8) -> Reto {
    let largo = 4 + n as usize / 2;
    let mut v: Vec<u8> = Vec::new();
    while v.len() < largo {
        let d = r.gen_range(0..10);
        if v.last() != Some(&d) {
            v.push(d);
        }
    }
    let reves = n >= 4 && r.gen_bool(0.4);
    let junto = |v: &[u8], s: &str| v.iter().map(u8::to_string).collect::<Vec<_>>().join(s);
    let texto = junto(&v, " ");
    let mut orden = v.clone();
    if reves {
        orden.reverse();
    }
    let modo = if reves { "al revés" } else { "en orden" };
    let mut reto = Reto::nuevo("secuencia", n, format!("{texto}, {modo}"), json!({ "texto": texto, "reves": reves }), junto(&orden, ""), "Agruparlos de dos en dos o de tres en tres ayuda a retenerlos".into());
    reto.mostrar_ms = 700 * largo as u64;
    reto
}

fn posiciones(r: &mut ThreadRng, n: u8) -> Reto {
    let lado: u32 = match n {
        1..=2 => 3,
        3..=6 => 4,
        _ => 5,
    };
    let cuantas = 3 + n as usize / 2;
    let mut todas: Vec<u32> = (0..lado * lado).collect();
    todas.shuffle(r);
    let mut v = todas[..cuantas].to_vec();
    v.sort();
    let lista = v.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let mut reto = Reto::nuevo("posiciones", n, format!("{cuantas} casillas en una cuadrícula de {lado} × {lado}"), json!({ "lado": lado, "casillas": v }), lista, "Buscar una figura entre las casillas ayuda más que contarlas".into());
    reto.mostrar_ms = 1200 + 200 * cuantas as u64;
    reto
}

fn serie(r: &mut ThreadRng, n: u8) -> Reto {
    let (v, exp): (Vec<i64>, String) = match n {
        1..=2 => {
            let (a, p) = (r.gen_range(1..=20), r.gen_range(2..=if n == 1 { 6 } else { 13 }));
            ((0..6).map(|i| a + p * i).collect(), format!("Se suma {p} cada vez"))
        }
        3..=4 => {
            let (a, d, k) = (r.gen_range(1..=12), r.gen_range(2..=5), r.gen_range(1..=n as i64 - 1));
            let mut v = vec![a];
            for i in 0..5 {
                v.push(v[i] + d + k * i as i64);
            }
            (v, format!("Lo que se suma crece de {k} en {k}, empezando en {d}"))
        }
        5..=6 => {
            if r.gen() {
                let (a, s, q) = (r.gen_range(10..=30), r.gen_range(6..=12), r.gen_range(2..=5));
                let mut v = vec![a];
                for i in 0..6 {
                    v.push(v[i] + if i % 2 == 0 { s } else { -q });
                }
                (v, format!("Se alterna sumar {s} y restar {q}"))
            } else {
                let (a, m) = (r.gen_range(2..=5), r.gen_range(2..=3));
                ((0..6).map(|i| a * i64::pow(m, i)).collect(), format!("Se multiplica por {m} cada vez"))
            }
        }
        7..=8 => {
            if r.gen() {
                let (a, b) = (r.gen_range(1..=6), r.gen_range(3..=9));
                let mut v = vec![a, b];
                for i in 2..7 {
                    v.push(v[i - 1] + v[i - 2]);
                }
                (v, "Cada número es la suma de los dos anteriores".into())
            } else {
                let (k, d) = (r.gen_range(1..=12), r.gen_range(1..=4));
                ((d..d + 6).map(|i| i * i + k).collect(), format!("Son cuadrados ({d}², {}², …) más {k}", d + 1))
            }
        }
        _ => {
            if r.gen() {
                let (a, p, b, q) = (r.gen_range(2..=15), r.gen_range(3..=9), r.gen_range(30..=60), r.gen_range(2..=7));
                ((0..8).map(|i| if i % 2 == 0 { a + p * (i / 2) } else { b - q * (i / 2) }).collect(), format!("Son dos series intercaladas: una suma {p} y la otra resta {q}"))
            } else {
                let (a, k) = (r.gen_range(2..=6), r.gen_range(1..=5));
                let mut v = vec![a];
                for i in 0..5 {
                    v.push(v[i] * 2 + k);
                }
                (v, format!("Se multiplica por 2 y se suma {k}"))
            }
        }
    };
    let (ultimo, vista) = v.split_last().unwrap();
    let texto = vista.iter().map(i64::to_string).collect::<Vec<_>>().join(", ") + ", ?";
    Reto::nuevo("serie", n, texto.clone(), json!({ "texto": texto }), ultimo, exp)
}

fn palabras(r: &mut ThreadRng, n: u8) -> Reto {
    let letra = *["a", "b", "c", "d", "e", "f", "g", "l", "m", "p", "r", "s", "t", "v"].choose(r).unwrap();
    let (fin, minimo, meta) = match n {
        1..=4 => ("", 3, 4 + n as u64),
        5..=7 => ("", 6, n as u64),
        _ => (*["a", "o", "r"].choose(r).unwrap(), 4, n as u64 - 2),
    };
    let mayus = letra.to_uppercase();
    let mut regla = format!("{meta} palabras que empiecen con {mayus}");
    if !fin.is_empty() {
        regla += &format!(" y terminen en {}", fin.to_uppercase());
    } else if minimo > 3 {
        regla += &format!(" y tengan {minimo} letras o más");
    }
    let datos = json!({ "texto": mayus, "regla": regla, "letra": letra, "fin": fin, "minimo": minimo, "meta": meta, "segundos": 40 });
    Reto::nuevo("palabras", n, regla.clone(), datos, regla, "Pensar por temas (comida, casa, trabajo) saca más palabras que ir letra por letra".into())
}

pub const NOMBRES: [&str; 14] = ["Ana", "Luis", "Marta", "Pedro", "Sofía", "Carlos", "Elena", "Jorge", "Lucía", "Tomás", "Nora", "Iván", "Clara", "Hugo"];

fn orden(r: &mut ThreadRng, n: u8) -> Reto {
    let cuantos = match n {
        1..=2 => 3,
        3..=5 => 4,
        6..=8 => 5,
        _ => 6,
    };
    let fila: Vec<&str> = NOMBRES.choose_multiple(r, cuantos).copied().collect();
    let mut pistas: Vec<String> = fila
        .windows(2)
        .map(|p| if n >= 2 && r.gen_bool(0.5) { format!("{} llegó después de {}.", p[1], p[0]) } else { format!("{} llegó antes que {}.", p[0], p[1]) })
        .collect();
    pistas.shuffle(r);
    // Desde el nivel 4 también se pregunta por puestos intermedios
    let puesto = if n >= 4 { r.gen_range(0..cuantos) } else { *[0, cuantos - 1].choose(r).unwrap() };
    let pregunta = if puesto == 0 {
        "¿Quién llegó primero?".to_string()
    } else if puesto == cuantos - 1 {
        "¿Quién llegó de último?".into()
    } else {
        format!("¿Quién llegó en el puesto {}?", puesto + 1)
    };
    let mut opciones = fila.clone();
    opciones.sort();
    let texto = pistas.join(" ");
    Reto::nuevo("orden", n, format!("{texto} {pregunta}"), json!({ "texto": texto, "pregunta": pregunta, "opciones": opciones }), fila[puesto], format!("El orden era: {}", fila.join(", ")))
}

/// Crea un dato para memorizar y la pregunta que saldrá más tarde.
pub fn recuerdo(nivel: u8, ahora: i64) -> Pendiente {
    let r = &mut rand::thread_rng();
    let n = nivel.clamp(1, 10);
    let quien = *NOMBRES.choose(r).unwrap();
    let opciones = |banco: &[&str], buena: &str, r: &mut ThreadRng| {
        let mut v: Vec<String> = banco.iter().filter(|x| **x != buena).map(|x| x.to_string()).collect();
        v.shuffle(r);
        v.truncate(if n < 5 { 3 } else { 5 });
        v.push(buena.to_string());
        v.shuffle(r);
        v
    };
    let (frase, pregunta, datos, respuesta) = match r.gen_range(0..3) {
        0 => {
            let cifras = 3 + (n as u32 - 1) / 3;
            let num = r.gen_range(10i64.pow(cifras - 1)..10i64.pow(cifras));
            let p = format!("¿Cuál era el número del casillero de {quien}?");
            (format!("El casillero de {quien} es el {num}."), p.clone(), json!({ "pregunta": p, "numero": true }), num.to_string())
        }
        1 => {
            let dias = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
            let (dia, hora) = (*dias.choose(r).unwrap(), r.gen_range(2..=11));
            let p = format!("¿Qué día venía {quien}?");
            let o = opciones(&dias, dia, r);
            (format!("{quien} viene el {dia} a las {hora}."), p.clone(), json!({ "pregunta": p, "opciones": o }), dia.to_string())
        }
        _ => {
            let cosas = ["un paraguas", "una linterna", "un cuaderno", "una llave", "un reloj", "una taza", "un martillo", "una bufanda", "un mapa", "una vela", "un peine", "una cuerda"];
            let v: Vec<&str> = cosas.choose_multiple(r, if n < 5 { 3 } else { 4 }).copied().collect();
            let (falta, resto) = v.split_last().unwrap();
            let p = format!("{quien} pidió {} y algo más. ¿Qué era?", resto.join(", "));
            let banco: Vec<&str> = cosas.iter().filter(|c| !resto.contains(c)).copied().collect();
            let o = opciones(&banco, falta, r);
            let mut mezcla = v.clone();
            mezcla.shuffle(r);
            let (u, m) = mezcla.split_last().unwrap();
            (format!("{quien} pidió {} y {u}.", m.join(", ")), p.clone(), json!({ "pregunta": p, "opciones": o }), falta.to_string())
        }
    };
    let reto = Reto::nuevo("recuerdo", n, pregunta, datos, respuesta, format!("El dato era: {frase}"));
    Pendiente { frase, desde: ahora, reto }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Resuelve sumas, restas, productos y porcentajes para no fiarse del generador.
    fn evaluar(t: &str) -> i64 {
        if let Some((p, a)) = t.split_once(" % de ") {
            let x = p.parse::<i64>().unwrap() * a.parse::<i64>().unwrap();
            assert_eq!(x % 100, 0, "porcentaje no exacto: {t}");
            return x / 100;
        }
        let (mut total, mut signo) = (0, 1);
        let mut prod: Option<i64> = None;
        for p in t.split(' ') {
            match p {
                "+" | "−" => {
                    total += signo * prod.take().unwrap();
                    signo = if p == "+" { 1 } else { -1 };
                }
                "×" => {}
                x => prod = Some(prod.unwrap_or(1) * x.parse::<i64>().unwrap()),
            }
        }
        total + signo * prod.unwrap()
    }

    #[test]
    fn todos_se_aciertan_con_su_respuesta() {
        for (tipo, ..) in TIPOS.iter().filter(|t| t.0 != "recuerdo" && t.0 != "palabras") {
            for nivel in 1..=10 {
                for _ in 0..300 {
                    let r = generar(tipo, nivel);
                    assert_eq!(&r.tipo, tipo);
                    assert!(r.corregir(&r.respuesta), "{r:?}");
                    assert!(!r.corregir("") && !r.corregir("99999999"), "{r:?}");
                }
            }
        }
    }

    #[test]
    fn el_calculo_es_correcto_y_no_negativo() {
        for nivel in 1..=10 {
            for _ in 0..500 {
                let r = generar("calculo", nivel);
                let v = evaluar(&r.pregunta);
                assert_eq!(v.to_string(), r.respuesta, "{}", r.pregunta);
                assert!(v >= 0, "{}", r.pregunta);
            }
        }
    }

    #[test]
    fn el_orden_tiene_una_sola_solucion() {
        for nivel in 1..=10 {
            for _ in 0..200 {
                let r = generar("orden", nivel);
                let ops: Vec<&str> = r.datos["opciones"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
                let mut antes: Vec<(String, String)> = vec![];
                for p in r.datos["texto"].as_str().unwrap().split_terminator('.') {
                    let p = p.trim();
                    if let Some((a, b)) = p.split_once(" llegó antes que ") {
                        antes.push((a.into(), b.into()));
                    } else {
                        let (b, a) = p.split_once(" llegó después de ").unwrap();
                        antes.push((a.into(), b.into()));
                    }
                }
                let mut actual = ops.iter().find(|o| !antes.iter().any(|(_, b)| b == *o)).unwrap().to_string();
                let mut fila = vec![actual.clone()];
                while let Some((_, b)) = antes.iter().find(|(a, _)| *a == actual) {
                    actual = b.clone();
                    fila.push(actual.clone());
                }
                assert_eq!(fila.len(), ops.len());
                assert_eq!(r.explicacion, format!("El orden era: {}", fila.join(", ")));
            }
        }
    }

    #[test]
    fn palabras_cuenta_solo_las_que_cumplen() {
        let d = json!({ "letra": "c", "fin": "", "minimo": 3, "meta": 3 });
        assert_eq!(palabras_validas(&d, "casa, Casa cárcel; perro ca\ncamión"), 3);
        let d = json!({ "letra": "c", "fin": "a", "minimo": 4, "meta": 3 });
        assert_eq!(palabras_validas(&d, "casa camino comida"), 2);
    }

    #[test]
    fn recuerdo_incluye_la_buena_una_vez() {
        for nivel in 1..=10 {
            for _ in 0..300 {
                let p = recuerdo(nivel, 0);
                assert!(p.reto.corregir(&p.reto.respuesta));
                assert!(p.frase.contains(&p.reto.respuesta), "{p:?}");
                if let Some(o) = p.reto.datos["opciones"].as_array() {
                    assert_eq!(o.iter().filter(|x| **x == p.reto.respuesta).count(), 1);
                }
            }
        }
    }
}
