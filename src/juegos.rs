//! Los juegos de la versión 1.1. `datos.forma` dice cómo se dibuja cada uno;
//! los que comparten forma no necesitan código propio en la interfaz.
use crate::bancos::*;
use crate::ejercicios::{normal, Reto, NOMBRES};
use rand::{rngs::ThreadRng, seq::SliceRandom, Rng};
use serde_json::{json, Value};

pub const FORMAS: [&str; 8] = ["círculo", "cuadrado", "triángulo", "estrella", "rombo", "corazón", "cruz", "luna"];
pub const COLORES: [&str; 4] = ["rojo", "azul", "verde", "amarillo"];

pub fn generar(r: &mut ThreadRng, tipo: &str, n: u8) -> Option<Reto> {
    let k = n as usize;
    Some(match tipo {
        "parejas" => parejas(r, n, k),
        "simon" => simon(r, n, k),
        "falta" => falta(r, n, k),
        "lista" => lista(r, n, k),
        "colores" => colores(r, n, k),
        "intruso" => intruso(r, n),
        "contar" => contar(r, n, k),
        "numeros" => numeros(r, n),
        "frena" => frena(r, n, k),
        "reflejos" => reflejos(r, n),
        "anagrama" => anagrama(r, n, k),
        "vocales" => vocales(r, n, k),
        "significado" => significado(r, n, k),
        "analogia" => analogia(r, n),
        "sobra" => sobra(r, n),
        "compara" => compara(r, n),
        "signos" => signos(r, n),
        "objetivo" => objetivo(r, n, k),
        "reloj" => reloj(r, n),
        "balanza" => balanza(r, n),
        "culpable" => culpable(r, n),
        "sudoku" => sudoku(r, n, k),
        "rotacion" => rotacion(r, n, k),
        "camino" => camino(r, n, k),
        "reflejo" => reflejo(r, n, k),
        _ => return None,
    })
}

fn mezclar<T: Clone>(r: &mut ThreadRng, v: &[T]) -> Vec<T> {
    let mut v = v.to_vec();
    v.shuffle(r);
    v
}
fn lista_de<T: ToString>(v: &[T]) -> String {
    v.iter().map(T::to_string).collect::<Vec<_>>().join(",")
}
fn lugar(i: usize, lado: usize) -> String {
    format!("fila {}, columna {}", i / lado + 1, i % lado + 1)
}
/// Fichas distintas, escritas como «forma-color».
fn fichas(r: &mut ThreadRng, cuantas: usize) -> Vec<String> {
    let todas: Vec<String> = (0..FORMAS.len()).flat_map(|f| (0..COLORES.len()).map(move |c| format!("{f}-{c}"))).collect();
    todas.choose_multiple(r, cuantas).cloned().collect()
}
fn nombre_ficha(f: &str) -> String {
    let (a, b) = f.split_once('-').unwrap();
    format!("{} {}", FORMAS[a.parse::<usize>().unwrap()], COLORES[b.parse::<usize>().unwrap()])
}
/// Una buena y las demás distintas de ella, en orden al azar.
fn opciones(r: &mut ThreadRng, buena: &str, malas: Vec<String>, cuantas: usize) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for m in mezclar(r, &malas) {
        if m != buena && !v.contains(&m) && v.len() + 1 < cuantas {
            v.push(m);
        }
    }
    v.push(buena.to_string());
    v.shuffle(r);
    v
}

// ── Memoria ──────────────────────────────────────────────────────────────

fn parejas(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let pares = 3 + k / 2;
    let f = fichas(r, pares);
    let cartas = mezclar(r, &[f.clone(), f].concat());
    let datos = json!({ "forma": "parejas", "cartas": cartas, "fallos": 2 });
    Reto::nuevo("parejas", n, format!("{pares} parejas, con dos fallos como máximo"), datos, 0, "Recorrer las cartas por filas ayuda a recordar dónde estaba cada una".into()).mostrando(1500 + 700 * pares as u64)
}

fn simon(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let largo = 3 + k / 2;
    let mut v: Vec<usize> = Vec::new();
    while v.len() < largo {
        let c = r.gen_range(0..9);
        if v.last() != Some(&c) {
            v.push(c);
        }
    }
    let exp = format!("El recorrido era: {}", v.iter().map(|c| (c + 1).to_string()).collect::<Vec<_>>().join(", ") + " (contando por filas)");
    Reto::nuevo("simon", n, format!("Un recorrido de {largo} luces"), json!({ "forma": "simon", "luces": v }), lista_de(&v), exp).mostrando(600 * largo as u64 + 500)
}

fn falta(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let cuantas = 4 + k / 2;
    let f = fichas(r, cuantas + 3);
    let (vistas, otras) = f.split_at(cuantas);
    let buena = vistas[0].clone();
    let quedan = mezclar(r, &vistas[1..]);
    let ops = opciones(r, &buena, otras.to_vec(), 4);
    let datos = json!({ "forma": "opciones", "previo_fichas": mezclar(r, vistas), "fichas": quedan, "pie": "¿Cuál falta?", "opciones": ops, "son_fichas": true });
    Reto::nuevo("falta", n, format!("Una ficha que desaparece entre {cuantas}"), datos, &buena, format!("Faltaba: {}", nombre_ficha(&buena))).mostrando(1000 + 600 * cuantas as u64)
}

fn lista(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let cuantas = 3 + k / 2;
    let banco: Vec<&str> = SUELTAS.iter().filter(|p| p.chars().count() <= 8).copied().collect();
    let v: Vec<&str> = banco.choose_multiple(r, cuantas * 2).copied().collect();
    let buenas = &v[..cuantas];
    let datos = json!({ "forma": "marcar", "previo": buenas, "pie": format!("Marca las {cuantas} que estaban"), "opciones": mezclar(r, &v), "cuantas": cuantas });
    Reto::nuevo("lista", n, format!("Recordar {cuantas} palabras"), datos, lista_de(buenas), format!("Eran: {}", buenas.join(", "))).mostrando(1000 + 900 * cuantas as u64)
}

// ── Atención ─────────────────────────────────────────────────────────────

fn colores(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let rondas = 6 + k / 2;
    let mut resp = Vec::new();
    let v: Vec<Value> = (0..rondas)
        .map(|_| {
            let (p, t) = (r.gen_range(0..4), r.gen_range(0..4));
            // Desde el nivel 5 a veces se pregunta por la palabra y no por la tinta
            let palabra = n >= 5 && r.gen_bool(0.4);
            resp.push(if palabra { p } else { t });
            json!({ "palabra": p, "tinta": t, "lee": palabra })
        })
        .collect();
    let segundos = rondas as f64 * (3.4 - 0.16 * n as f64);
    let datos = json!({ "forma": "colores", "rondas": v, "nombres": COLORES, "segundos": segundos.round() });
    Reto::nuevo("colores", n, format!("{rondas} palabras de colores contra el reloj"), datos, lista_de(&resp), "Leer es automático: desenfocar un poco la vista ayuda a ver solo la tinta".into())
}

fn intruso(r: &mut ThreadRng, n: u8) -> Reto {
    let lado = 4 + (n as usize - 1) / 2;
    let pares: &[(&str, &str)] = match n {
        1..=3 => &[("O", "X"), ("A", "H"), ("S", "Z"), ("7", "4")],
        4..=7 => &[("E", "F"), ("P", "R"), ("M", "N"), ("8", "3"), ("6", "9"), ("V", "Y")],
        _ => &[("O", "Q"), ("b", "d"), ("p", "q"), ("C", "G"), ("8", "B"), ("5", "S")],
    };
    let (mut a, mut b) = *pares.choose(r).unwrap();
    if r.gen() {
        std::mem::swap(&mut a, &mut b);
    }
    let donde = r.gen_range(0..lado * lado);
    let celdas: Vec<&str> = (0..lado * lado).map(|i| if i == donde { b } else { a }).collect();
    let datos = json!({ "forma": "tablero", "lado": lado, "celdas": celdas, "pie": "Toca la que es distinta" });
    Reto::nuevo("intruso", n, format!("Encontrar «{b}» entre «{a}»"), datos, donde, format!("Estaba en la {}", lugar(donde, lado)))
}

fn contar(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let total = 14 + 3 * k;
    let (f, c) = (r.gen_range(0..FORMAS.len()), r.gen_range(0..4));
    let con_color = n >= 4;
    let parecidas: Vec<usize> = mezclar(r, &(0..FORMAS.len()).filter(|x| *x != f).collect::<Vec<_>>())[..2].to_vec();
    let buenas = r.gen_range(3..=5 + k / 2);
    let mut v: Vec<String> = Vec::new();
    for i in 0..total {
        if i < buenas {
            let color = if con_color { c } else { r.gen_range(0..4) };
            v.push(format!("{f}-{color}"));
        } else if con_color && r.gen_bool(0.35) {
            // Misma forma en otro color, para obligar a mirar las dos cosas
            v.push(format!("{f}-{}", (c + r.gen_range(1..4)) % 4));
        } else {
            v.push(format!("{}-{}", parecidas.choose(r).unwrap(), r.gen_range(0..4)));
        }
    }
    v.shuffle(r);
    let que = if con_color { format!("{} de color {}", FORMAS[f], COLORES[c]) } else { FORMAS[f].to_string() };
    let muestra = if con_color { format!("{f}-{c}") } else { format!("{f}-x") };
    let datos = json!({ "forma": "campo", "fichas": v, "chicas": true, "muestra": muestra, "pie": "¿Cuántas hay como esta?", "numero": true });
    Reto::nuevo("contar", n, format!("Contar las fichas: {que}, entre {total}"), datos, buenas, "Contar fila por fila evita saltarse o repetir alguna".into())
}

fn numeros(r: &mut ThreadRng, n: u8) -> Reto {
    let (lado, segundos): (usize, i64) = match n {
        1..=2 => (3, 20 - 3 * n as i64),
        3..=6 => (4, 48 - 4 * n as i64),
        _ => (5, 95 - 5 * n as i64),
    };
    let total = lado * lado;
    let baja = n >= 5 && r.gen_bool(0.4);
    let v = mezclar(r, &(1..=total).collect::<Vec<_>>());
    let pregunta = if baja { format!("Del {total} al 1") } else { format!("Del 1 al {total}") };
    let datos = json!({ "forma": "numeros", "lado": lado, "celdas": v, "baja": baja, "segundos": segundos, "pie": pregunta });
    Reto::nuevo("numeros", n, format!("{pregunta} en {segundos} segundos"), datos, total, "Mirar al centro y buscar con el rabillo del ojo es más rápido que recorrer filas".into())
}

fn frena(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let total = 10 + k / 2;
    // Pocas señales de «no»: así el dedo se acostumbra y cuesta frenarlo
    let nos = 3 + k / 4;
    let v = mezclar(r, &(0..total).map(|i| (i >= nos) as u8).collect::<Vec<_>>());
    let (si, no) = match n {
        1..=3 => ("0-2", "1-0"),
        4..=7 => ("0-1", "0-0"),
        _ => ("1-1", "4-1"),
    };
    let ms = 1150 - 55 * n as u64;
    let datos = json!({ "forma": "frena", "senales": v, "si": si, "no": no, "ms": ms });
    Reto::nuevo("frena", n, format!("Frenar a tiempo en {nos} de {total} señales"), datos, lista_de(&v), "Se permite un solo despiste. Vale más ir un poco más lento que adelantarse".into())
}

/// Cinco toques; cuenta el promedio. La espera cambia para que no se pueda adivinar.
fn reflejos(r: &mut ThreadRng, n: u8) -> Reto {
    let meta = 480 - 20 * n as u64;
    let esperas: Vec<u64> = (0..5 + ADELANTOS).map(|_| r.gen_range(1200..=3800)).collect();
    let datos = json!({ "forma": "reflejos", "toques": 5, "esperas": esperas, "adelantos": ADELANTOS, "meta": meta });
    let exp = format!("En este nivel se pide un promedio de {meta} ms o menos");
    Reto::nuevo("reflejos", n, format!("Reaccionar en {meta} ms o menos"), datos, format!("0;{}", lista_de(&[meta; 5])), exp)
}
/// Veces que se puede tocar antes de tiempo; a la siguiente se pierde.
const ADELANTOS: usize = 2;

/// Promedio en milisegundos de un «adelantos;toque,toque…». Menos es mejor, y de aquí sale el récord.
/// Nadie reacciona en menos de 100 ms: eso es haberse adelantado.
pub fn marca(reto: &Reto, valor: &str) -> Option<u32> {
    if reto.tipo != "reflejos" {
        return None;
    }
    let (antes, toques) = valor.split_once(';')?;
    let v = toques.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<u32>>>()?;
    let vale = antes.parse::<usize>().ok()? <= ADELANTOS && v.len() == 5 && v.iter().all(|x| (100..=1500).contains(x));
    vale.then(|| (v.iter().sum::<u32>() as f64 / 5.0).round() as u32)
}

// ── Lenguaje ─────────────────────────────────────────────────────────────

fn todas() -> impl Iterator<Item = &'static str> {
    SUELTAS.iter().copied().chain(CATEGORIAS.iter().flat_map(|c| c.2.iter().copied())).filter(|p| !p.contains(' '))
}
fn letras(p: &str) -> Vec<char> {
    normal(p).chars().collect()
}
fn con_largo(v: Vec<&'static str>, min: usize, max: usize) -> Vec<&'static str> {
    v.into_iter().filter(|p| (min..=max).contains(&p.chars().count())).collect()
}

fn anagrama(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let largo = 4 + (k - 1) / 2;
    let p = *con_largo(todas().collect(), largo, largo + 1).choose(r).unwrap();
    let ordenar = |p: &str| {
        let mut l = letras(p);
        l.sort();
        l
    };
    let validas: Vec<String> = todas().filter(|q| ordenar(q) == ordenar(p)).map(normal).collect();
    let mut m = letras(p);
    while validas.contains(&m.iter().collect::<String>()) {
        m.shuffle(r);
    }
    let texto = m.iter().map(|c| c.to_uppercase().to_string()).collect::<Vec<_>>().join(" ");
    let datos = json!({ "forma": "campo", "texto": texto, "pie": "Ordena las letras y forma una palabra", "validas": validas });
    Reto::nuevo("anagrama", n, texto, datos, p, "Probar primero con terminaciones comunes (-ar, -or, -ía, -ón) da pistas".into())
}

fn vocales(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let (min, max) = if n <= 3 { (4, 6) } else if n <= 7 { (6, 8) } else { (8, 14) };
    let banco: Vec<(&str, &str)> = CATEGORIAS.iter().flat_map(|c| c.2.iter().map(move |p| (c.0, *p))).filter(|(_, p)| !p.contains(' ') && (min..=max).contains(&p.chars().count())).collect();
    let (cat, p) = *banco.choose(r).unwrap();
    let tapar = |p: &str| letras(p).iter().map(|c| if "aeiou".contains(*c) { "_".to_string() } else { c.to_uppercase().to_string() }).collect::<Vec<_>>().join(" ");
    let texto = tapar(p);
    // Con pista de categoría hasta el nivel 6; después, a pelo
    let pie = if k <= 6 { format!("Completa las vocales. Pista: {cat}") } else { "Completa las vocales".into() };
    let validas: Vec<String> = todas().filter(|q| tapar(q) == texto).map(normal).collect();
    Reto::nuevo("vocales", n, texto.clone(), json!({ "forma": "campo", "texto": texto, "pie": pie, "validas": validas }), p, format!("Era: {p} ({cat})"))
}

fn significado(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    // Una ventana del banco que avanza con el nivel
    let ini = (k - 1) * 4;
    let i = r.gen_range(ini..(ini + 24).min(SIGNIFICADOS.len()));
    let (p, s, a) = SIGNIFICADOS[i];
    let sinonimo = r.gen_bool(0.5);
    let (buena, trampa) = if sinonimo { (s, a) } else { (a, s) };
    let malas: Vec<String> = SIGNIFICADOS.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| if r.gen() { x.1 } else { x.2 }.to_string()).collect();
    let mut ops = opciones(r, buena, malas, if n < 4 { 3 } else { 4 });
    if n >= 3 {
        let j = ops.iter().position(|o| o != buena).unwrap();
        ops[j] = trampa.into();
    }
    let que = if sinonimo { "lo mismo que" } else { "lo contrario de" };
    let pregunta = format!("¿Qué significa {que} «{p}»?");
    let datos = json!({ "forma": "opciones", "texto": p, "pie": format!("¿Cuál significa {que} esta?"), "opciones": ops });
    Reto::nuevo("significado", n, pregunta, datos, buena, format!("{p}: parecido a {s}, contrario de {a}"))
}

fn analogia(r: &mut ThreadRng, n: u8) -> Reto {
    let rel = *RELACIONES.choose(r).unwrap();
    let v = mezclar(r, rel);
    let ((a, b), (c, d)) = (v[0], v[1]);
    let malas = v[2..].iter().map(|x| x.1.to_string()).collect();
    let mut ops = opciones(r, d, malas, if n < 5 { 3 } else { 5 });
    // La trampa de siempre: la respuesta del primer par
    if n >= 3 {
        let j = ops.iter().position(|o| o != d).unwrap();
        ops[j] = b.into();
    }
    let texto = format!("{a} es a {b} como {c} es a…");
    Reto::nuevo("analogia", n, texto.clone(), json!({ "forma": "opciones", "texto": texto, "opciones": ops }), d, format!("{a} → {b}, {c} → {d}"))
}

fn sobra(r: &mut ThreadRng, n: u8) -> Reto {
    // En los niveles altos la que sobra es de una categoría parecida
    let cerca = n >= 5;
    let (a, b) = loop {
        let v: Vec<_> = CATEGORIAS.choose_multiple(r, 2).collect();
        if (v[0].1 == v[1].1) == cerca {
            break (v[0], v[1]);
        }
    };
    let cuantas = if n < 4 { 3 } else { 5 };
    let mut ops: Vec<&str> = a.2.choose_multiple(r, cuantas).copied().collect();
    let buena = *b.2.choose(r).unwrap();
    ops.push(buena);
    ops.shuffle(r);
    Reto::nuevo("sobra", n, format!("¿Cuál sobra? {}", ops.join(", ")), json!({ "forma": "opciones", "texto": "¿Cuál no va con las demás?", "opciones": ops }), buena, format!("Las demás eran de la categoría «{}»; {buena}, de «{}»", a.0, b.0))
}

// ── Números ──────────────────────────────────────────────────────────────

/// Evalúa respetando que la multiplicación va primero.
fn evaluar(nums: &[i64], ops: &[char]) -> i64 {
    let (mut total, mut prod, mut signo) = (0, nums[0], 1);
    for (x, o) in nums[1..].iter().zip(ops) {
        if *o == '×' {
            prod *= x;
        } else {
            total += signo * prod;
            prod = *x;
            signo = if *o == '+' { 1 } else { -1 };
        }
    }
    total + signo * prod
}

fn expresion(r: &mut ThreadRng, v: i64) -> String {
    let divisores: Vec<i64> = (3..=12).filter(|d| v % d == 0 && v / d > 2).collect();
    match r.gen_range(0..3) {
        0 if !divisores.is_empty() => {
            let d = divisores.choose(r).unwrap();
            format!("{} × {d}", v / d)
        }
        1 => {
            let b = r.gen_range(6..40);
            format!("{} − {b}", v + b)
        }
        _ => {
            let a = r.gen_range(v / 4..=v * 3 / 4);
            format!("{a} + {}", v - a)
        }
    }
}

fn compara(r: &mut ThreadRng, n: u8) -> Reto {
    let base = r.gen_range(15 + 5 * n as i64..=30 + 12 * n as i64);
    let dif = if r.gen_bool(0.2) { 0 } else { r.gen_range(1..=(12 - n as i64).max(2)) * if r.gen() { 1 } else { -1 } };
    let a = expresion(r, base);
    let b = loop {
        let b = expresion(r, base + dif);
        if b != a {
            break b;
        }
    };
    let buena = if dif == 0 { "Son iguales".into() } else if dif > 0 { b.clone() } else { a.clone() };
    let datos = json!({ "forma": "opciones", "texto": "¿Cuál es mayor?", "opciones": [a, b, "Son iguales"] });
    Reto::nuevo("compara", n, format!("¿Cuál es mayor, {a} o {b}?"), datos, buena, format!("{a} = {base}; {b} = {}", base + dif))
}

fn combinaciones(cuantos: usize) -> Vec<Vec<char>> {
    (0..cuantos).fold(vec![vec![]], |v, _| v.iter().flat_map(|c| ['+', '−', '×'].map(|o| [c.clone(), vec![o]].concat())).collect())
}

fn signos(r: &mut ThreadRng, n: u8) -> Reto {
    let cuantos = if n <= 2 { 1 } else if n <= 7 { 2 } else { 3 };
    let todas = combinaciones(cuantos);
    loop {
        let nums: Vec<i64> = (0..=cuantos).map(|_| r.gen_range(2..=if n < 5 { 9 } else { 12 })).collect();
        let ops = todas.choose(r).unwrap();
        let total = evaluar(&nums, ops);
        // Solo sirve si no hay otra combinación que dé lo mismo
        if total < 1 || todas.iter().filter(|o| evaluar(&nums, o) == total).count() != 1 {
            continue;
        }
        let junto = |o: &[char]| o.iter().map(char::to_string).collect::<Vec<_>>().join("  ");
        let con = |f: &dyn Fn(usize) -> String| nums.iter().enumerate().map(|(i, x)| if i == 0 { x.to_string() } else { format!("{} {x}", f(i - 1)) }).collect::<Vec<_>>().join(" ");
        let texto = format!("{} = {total}", con(&|_| "?".into()));
        let malas = todas.iter().map(|o| junto(o)).collect();
        let buena = junto(ops);
        let opc = opciones(r, &buena, malas, if cuantos == 1 { 3 } else { 4 });
        let exp = format!("{} = {total}", con(&|i| ops[i].to_string()));
        return Reto::nuevo("signos", n, texto.clone(), json!({ "forma": "opciones", "texto": texto, "pie": "¿Qué signos faltan, en orden?", "opciones": opc }), buena, exp);
    }
}

fn objetivo(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let cuantos = 6 + k / 3;
    let v: Vec<i64> = (0..cuantos).map(|_| r.gen_range(2..=9 + 3 * n as i64)).collect();
    let usados = mezclar(r, &(0..cuantos).collect::<Vec<_>>())[..2 + k / 4].to_vec();
    let total: i64 = usados.iter().map(|i| v[*i]).sum();
    let suma = usados.iter().map(|i| v[*i].to_string()).collect::<Vec<_>>().join(" + ");
    let datos = json!({ "forma": "objetivo", "numeros": v, "total": total });
    Reto::nuevo("objetivo", n, format!("Sumar {total} con {}", v.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")), datos, lista_de(&usados), format!("Una forma: {suma} = {total}"))
}

fn reloj(r: &mut ThreadRng, n: u8) -> Reto {
    let paso = if n <= 3 { 15 } else if n <= 6 { 5 } else { 1 };
    let hora = |m: i64| format!("{}:{:02}", m.rem_euclid(1440) / 60, m.rem_euclid(60));
    let ini = r.gen_range(6 * 60 / paso..22 * 60 / paso) * paso;
    let dur = r.gen_range(20 / paso + 1..=(60 + 45 * n as i64) / paso) * paso;
    let dicho = match (dur / 60, dur % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    };
    let atras = n >= 4 && r.gen();
    let fin = if atras { ini - dur } else { ini + dur };
    let texto = if atras { format!("Son las {}. ¿Qué hora era hace {dicho}?", hora(ini)) } else { format!("Son las {}. ¿Qué hora será en {dicho}?", hora(ini)) };
    let malas = [-60, 60, -10, 10, -20, 20, 50, -50].iter().map(|d| hora(fin + d)).collect();
    let buena = hora(fin);
    let ops = opciones(r, &buena, malas, 4);
    Reto::nuevo("reloj", n, texto.clone(), json!({ "forma": "opciones", "texto": texto, "opciones": ops }), &buena, format!("{} {} {dicho} = {buena}. Primero las horas y después los minutos", hora(ini), if atras { "−" } else { "+" }))
}

// ── Lógica ───────────────────────────────────────────────────────────────

fn balanza(r: &mut ThreadRng, n: u8) -> Reto {
    let cuantas = if n <= 4 { 2 } else { 3 };
    let f: Vec<String> = mezclar(r, &(0..FORMAS.len()).collect::<Vec<_>>())[..cuantas].iter().enumerate().map(|(i, f)| format!("{f}-{}", [1, 3, 0][i])).collect();
    let v: Vec<i64> = (0..cuantas).map(|_| r.gen_range(2..=6 + 2 * n as i64)).collect();
    // Cada línea despeja una ficha a partir de la anterior: siempre hay solución única
    let rep = if n <= 2 { 2 } else { r.gen_range(2..=3) };
    let mut lineas = vec![(vec![f[0].clone(); rep], v[0] * rep as i64)];
    for i in 1..cuantas {
        let m = if n >= 7 { 2 } else { 1 };
        let mut fila = vec![f[i - 1].clone(); m];
        fila.push(f[i].clone());
        lineas.push((fila, v[i - 1] * m as i64 + v[i]));
    }
    let ultimo = cuantas - 1;
    let exp = f.iter().zip(&v).map(|(f, v)| format!("{} = {v}", FORMAS[f.split_once('-').unwrap().0.parse::<usize>().unwrap()])).collect::<Vec<_>>().join(", ");
    let datos = json!({ "forma": "campo", "balanzas": lineas, "muestra": f[ultimo], "pie": "¿Cuánto vale esta?", "numero": true });
    let texto = lineas.iter().map(|(l, t)| format!("{} = {t}", l.iter().map(|f| FORMAS[f.split_once('-').unwrap().0.parse::<usize>().unwrap()]).collect::<Vec<_>>().join(" + "))).collect::<Vec<_>>().join("; ");
    Reto::nuevo("balanza", n, texto, datos, v[ultimo], exp)
}

fn culpable(r: &mut ThreadRng, n: u8) -> Reto {
    let k = if n <= 4 { 3 } else { 4 };
    let quien: Vec<&str> = NOMBRES.choose_multiple(r, k).copied().collect();
    loop {
        // (acusado, afirma que fue)
        let dichos: Vec<(usize, bool)> = (0..k).map(|i| (if r.gen_bool(0.3) { i } else { r.gen_range(0..k) }, r.gen_bool(0.45))).collect();
        let verdades = |c: usize| dichos.iter().filter(|(x, si)| (*x == c) == *si).count();
        let meta = if n >= 6 && r.gen() { k - 1 } else { 1 };
        let posibles: Vec<usize> = (0..k).filter(|c| verdades(*c) == meta).collect();
        let distintos = dichos.iter().enumerate().all(|(i, d)| !dichos[..i].contains(d));
        if posibles.len() != 1 || !distintos {
            continue;
        }
        let c = posibles[0];
        let frases: Vec<String> = dichos
            .iter()
            .enumerate()
            .map(|(i, (x, si))| {
                let d = match (*x == i, si) {
                    (true, true) => "Fui yo".to_string(),
                    (true, false) => "Yo no fui".into(),
                    (_, true) => format!("Fue {}", quien[*x]),
                    (_, false) => format!("No fue {}", quien[*x]),
                };
                format!("{}: «{d}»", quien[i])
            })
            .collect();
        let regla = if meta == 1 { "Solo una persona dice la verdad" } else { "Solo una persona miente" };
        let especial = dichos.iter().position(|(x, si)| ((*x == c) == *si) == (meta == 1)).unwrap();
        let exp = format!("Fue {}: así solo {} {}", quien[c], quien[especial], if meta == 1 { "dice la verdad" } else { "miente" });
        let datos = json!({ "forma": "opciones", "lineas": frases, "pie": format!("{regla}. ¿Quién fue?"), "opciones": quien });
        return Reto::nuevo("culpable", n, format!("{} {regla}. ¿Quién fue?", frases.join(" ")), datos, quien[c], exp);
    }
}

fn cabe(t: &[u8], i: usize, x: u8) -> bool {
    (0..16).all(|j| j == i || t[j] != x || (j / 4 != i / 4 && j % 4 != i % 4 && (j / 8 != i / 8 || j % 4 / 2 != i % 4 / 2)))
}
fn soluciones(t: &mut Vec<u8>, tope: usize) -> usize {
    let Some(i) = t.iter().position(|x| *x == 0) else { return 1 };
    let mut n = 0;
    for x in 1..=4 {
        if n < tope && cabe(t, i, x) {
            t[i] = x;
            n += soluciones(t, tope - n);
            t[i] = 0;
        }
    }
    n
}

fn sudoku(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    // De una solución base se obtienen las demás cambiando cifras, filas y columnas de cada bloque
    let base = [[1, 2, 3, 4], [3, 4, 1, 2], [2, 1, 4, 3], [4, 3, 2, 1]];
    let cifras = mezclar(r, &[1u8, 2, 3, 4]);
    let mut eje = |_| {
        let mut b = [[0usize, 1], [2, 3]];
        b.shuffle(r);
        b.iter_mut().for_each(|p| p.shuffle(r));
        b.concat()
    };
    let (filas, cols) = (eje(0), eje(1));
    let sol: Vec<u8> = (0..16).map(|i| cifras[base[filas[i / 4]][cols[i % 4]] - 1]).collect();
    let mut t = sol.clone();
    let mut quitar = 4 + k * 3 / 4;
    for i in mezclar(r, &(0..16).collect::<Vec<usize>>()) {
        if quitar == 0 {
            break;
        }
        t[i] = 0;
        if soluciones(&mut t, 2) == 1 {
            quitar -= 1;
        } else {
            t[i] = sol[i];
        }
    }
    let huecos = t.iter().filter(|x| **x == 0).count();
    let filas = sol.chunks(4).map(|f| f.iter().map(u8::to_string).collect::<String>()).collect::<Vec<_>>().join(" / ");
    Reto::nuevo("sudoku", n, format!("Sudoku de 4 × 4 con {huecos} huecos"), json!({ "forma": "sudoku", "celdas": t }), sol.iter().map(u8::to_string).collect::<String>(), format!("Quedaba así, por filas: {filas}"))
}

// ── Espacio ──────────────────────────────────────────────────────────────

type Figura = Vec<usize>;
fn transformar(f: &[usize], g: impl Fn(usize, usize) -> (usize, usize), lado: usize) -> Figura {
    let mut v: Figura = f
        .iter()
        .map(|i| {
            let (y, x) = g(i / lado, i % lado);
            y * lado + x
        })
        .collect();
    v.sort();
    v
}
fn girar(f: &[usize], l: usize) -> Figura {
    transformar(f, |y, x| (x, l - 1 - y), l)
}
fn espejo(f: &[usize], l: usize) -> Figura {
    transformar(f, |y, x| (y, l - 1 - x), l)
}
/// Pegada a la esquina, para que no se distinga por el sitio que ocupa.
fn ajustar(f: &[usize], l: usize) -> Figura {
    let (y0, x0) = (f.iter().map(|i| i / l).min().unwrap(), f.iter().map(|i| i % l).min().unwrap());
    transformar(f, |y, x| (y - y0, x - x0), l)
}
fn figuras(r: &mut ThreadRng, buena: Figura, malas: Vec<Figura>) -> (Vec<Figura>, usize) {
    let mut v = malas;
    v.push(buena.clone());
    v.shuffle(r);
    let i = v.iter().position(|f| *f == buena).unwrap();
    (v, i)
}

fn rotacion(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let l = 4;
    let tam = 4 + k / 3;
    loop {
        let mut f: Figura = vec![r.gen_range(0..l * l)];
        while f.len() < tam {
            let c = *f.choose(r).unwrap();
            let vecinas: Vec<usize> = [(c >= l, c.wrapping_sub(l)), (c + l < l * l, c + l), (c % l > 0, c.wrapping_sub(1)), (c % l < l - 1, c + 1)].iter().filter(|v| v.0 && !f.contains(&v.1)).map(|v| v.1).collect();
            if let Some(v) = vecinas.choose(r) {
                f.push(*v);
            }
        }
        let giros = |f: &[usize]| {
            let mut v = vec![ajustar(f, l)];
            for _ in 0..3 {
                v.push(ajustar(&girar(v.last().unwrap(), l), l));
            }
            v
        };
        let (buenas, malas) = (giros(&f), giros(&espejo(&f, l)));
        let unicas = |v: &[Figura]| v.iter().enumerate().all(|(i, x)| !v[..i].contains(x));
        // Solo sirven figuras que no son iguales a su espejo ni a sí mismas al girar
        if !unicas(&buenas) || malas.iter().any(|m| buenas.contains(m)) {
            continue;
        }
        let buena = buenas[r.gen_range(1..4)].clone();
        let malas = mezclar(r, &malas)[..if n <= 3 { 2 } else { 3 }].to_vec();
        let (ops, i) = figuras(r, buena, malas);
        let datos = json!({ "forma": "figuras", "lado": l, "figura": buenas[0], "opciones": ops, "pie": "¿Cuál es la misma figura, solo girada?" });
        return Reto::nuevo("rotacion", n, format!("Reconocer una figura girada de {tam} cuadros"), datos, i, format!("Era la {}.ª; las demás estaban en espejo", i + 1));
    }
}

fn reflejo(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let l = if n <= 3 { 3 } else if n <= 7 { 4 } else { 5 };
    loop {
        let mut f = mezclar(r, &(0..l * l).collect::<Vec<_>>())[..l + k / 2].to_vec();
        f.sort();
        let buena = espejo(&f, l);
        // Una con un cuadro movido, otra sin reflejar y otra de cabeza
        let mut movida = buena.clone();
        let j = r.gen_range(0..movida.len());
        movida[j] = *(0..l * l).filter(|c| !buena.contains(c)).collect::<Vec<_>>().choose(r).unwrap();
        movida.sort();
        let malas = vec![movida, f.clone(), transformar(&f, |y, x| (l - 1 - y, x), l)];
        if malas.contains(&buena) || malas[0] == malas[1] || malas[1] == malas[2] || malas[0] == malas[2] {
            continue;
        }
        let (ops, i) = figuras(r, buena, malas);
        let datos = json!({ "forma": "figuras", "lado": l, "figura": f, "opciones": ops, "pie": "¿Cómo se ve en un espejo puesto a su lado?" });
        return Reto::nuevo("reflejo", n, format!("El reflejo de una figura de {l} × {l}"), datos, i, format!("Era la {}.ª: la izquierda pasa a la derecha y lo demás no cambia", i + 1));
    }
}

fn camino(r: &mut ThreadRng, n: u8, k: usize) -> Reto {
    let l = 4 + k / 4;
    let ini = r.gen_range(0..l * l);
    let largo = 3 + k / 2 + k / 4;
    let (mut c, mut previa) = (ini, ini);
    let mut pasos = Vec::new();
    while pasos.len() < largo {
        let v: Vec<(&str, usize)> = [("↑", c >= l, c.wrapping_sub(l)), ("↓", c + l < l * l, c + l), ("←", c % l > 0, c.wrapping_sub(1)), ("→", c % l < l - 1, c + 1)].iter().filter(|x| x.1 && x.2 != previa).map(|x| (x.0, x.2)).collect();
        let (s, d) = *v.choose(r).unwrap();
        // Que el último paso no vuelva al punto de partida
        if pasos.len() + 1 == largo && d == ini {
            if v.len() == 1 {
                (c, previa) = (ini, ini);
                pasos.clear();
            }
            continue;
        }
        pasos.push(s);
        (previa, c) = (c, d);
    }
    let datos = json!({ "forma": "tablero", "lado": l, "celdas": vec![""; l * l], "inicio": ini, "texto": pasos.join(" "), "pie": "Sigue las flechas desde el punto y toca dónde terminas" });
    Reto::nuevo("camino", n, format!("Seguir {} desde la {}", pasos.join(" "), lugar(ini, l)), datos, c, format!("Terminaba en la {}", lugar(c, l)))
}

/// Corrección de los juegos que no se comparan letra por letra.
pub fn corregir(reto: &Reto, valor: &str) -> Option<bool> {
    let d = &reto.datos;
    let partes = |s: &str| s.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>();
    let num = || normal(valor).replace(' ', "").parse::<i64>().ok();
    Some(match reto.tipo.as_str() {
        "contar" | "balanza" | "numeros" => num() == reto.respuesta.parse().ok(),
        "parejas" => num().is_some_and(|f| (0..=d["fallos"].as_i64().unwrap_or(0)).contains(&f)),
        "colores" | "frena" => {
            let (a, b) = (partes(&reto.respuesta), partes(valor));
            a.len() == b.len() && a.iter().zip(&b).filter(|(x, y)| x != y).count() <= 1
        }
        "reflejos" => marca(reto, valor).is_some_and(|m| Some(m as u64) <= d["meta"].as_u64()),
        "lista" => {
            let (mut a, mut b) = (partes(&reto.respuesta), partes(valor));
            a.sort();
            b.sort();
            a == b
        }
        "anagrama" | "vocales" => d["validas"].as_array().is_some_and(|v| v.iter().any(|x| x.as_str() == Some(&normal(valor)))),
        "objetivo" => {
            let mut v: Vec<usize> = valor.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            v.sort();
            v.dedup();
            v.iter().map(|i| d["numeros"][*i].as_i64()).sum::<Option<i64>>().is_some_and(|s| Some(s) == d["total"].as_i64())
        }
        _ => return None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::ejercicios::generar;
    use std::collections::HashSet;

    fn cada(tipo: &str, veces: usize, f: impl Fn(&Reto)) {
        for nivel in 1..=10 {
            for _ in 0..veces {
                f(&generar(tipo, nivel));
            }
        }
    }
    fn textos(v: &Value) -> Vec<String> {
        v.as_array().unwrap().iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect()
    }

    #[test]
    fn las_opciones_no_se_repiten_y_traen_la_buena_una_vez() {
        for t in ["falta", "significado", "analogia", "sobra", "compara", "signos", "reloj", "culpable"] {
            cada(t, 300, |r| {
                let o = textos(&r.datos["opciones"]);
                assert_eq!(o.iter().collect::<HashSet<_>>().len(), o.len(), "{r:?}");
                assert_eq!(o.iter().filter(|x| **x == r.respuesta).count(), 1, "{r:?}");
            });
        }
        for t in ["rotacion", "reflejo"] {
            cada(t, 200, |r| {
                let o = textos(&r.datos["opciones"]);
                assert_eq!(o.iter().collect::<HashSet<_>>().len(), o.len(), "{r:?}");
                assert!(r.respuesta.parse::<usize>().unwrap() < o.len());
            });
        }
    }

    #[test]
    fn los_bancos_no_son_ambiguos() {
        let mut vistas = HashSet::new();
        for p in CATEGORIAS.iter().flat_map(|c| c.2) {
            assert!(vistas.insert(*p), "«{p}» está en dos categorías");
        }
        for rel in RELACIONES {
            assert_eq!(rel.iter().map(|x| x.1).collect::<HashSet<_>>().len(), rel.len());
        }
        let mut s = HashSet::new();
        for (p, a, b) in SIGNIFICADOS {
            for x in [p, a, b] {
                assert!(s.insert(x), "«{x}» se repite en los significados");
            }
        }
    }

    #[test]
    fn contar_y_numeros_cuadran() {
        cada("contar", 200, |r| {
            let m = r.datos["muestra"].as_str().unwrap();
            let clave = m.strip_suffix('x').unwrap_or(m);
            assert_eq!(textos(&r.datos["fichas"]).iter().filter(|f| f.starts_with(clave)).count().to_string(), r.respuesta);
        });
        cada("falta", 100, |r| {
            let antes = textos(&r.datos["previo_fichas"]);
            let quedan = textos(&r.datos["fichas"]);
            assert_eq!(antes.iter().filter(|f| !quedan.contains(f)).cloned().collect::<Vec<_>>(), vec![r.respuesta.clone()]);
        });
        cada("numeros", 20, |r| assert_eq!(textos(&r.datos["celdas"]).iter().collect::<HashSet<_>>().len().to_string(), r.respuesta));
        cada("balanza", 100, |r| {
            // Se resuelve línea a línea, como lo haría una persona
            let mut vale = std::collections::HashMap::new();
            for l in r.datos["balanzas"].as_array().unwrap() {
                let (f, t) = (textos(&l[0]), l[1].as_i64().unwrap());
                let sabido: i64 = f.iter().filter_map(|x| vale.get(x)).sum();
                let nuevas: Vec<_> = f.iter().filter(|x| !vale.contains_key(*x)).cloned().collect();
                assert_eq!((t - sabido) % nuevas.len() as i64, 0);
                vale.insert(nuevas[0].clone(), (t - sabido) / nuevas.len() as i64);
            }
            assert_eq!(vale[r.datos["muestra"].as_str().unwrap()].to_string(), r.respuesta);
        });
    }

    #[test]
    fn el_camino_llega_a_la_respuesta() {
        cada("camino", 200, |r| {
            let l = r.datos["lado"].as_i64().unwrap();
            let fin = r.datos["texto"].as_str().unwrap().split(' ').fold(r.datos["inicio"].as_i64().unwrap(), |c, p| c + match p { "↑" => -l, "↓" => l, "←" => -1, _ => 1 });
            assert_eq!(fin.to_string(), r.respuesta);
        });
    }

    #[test]
    fn el_sudoku_tiene_una_solucion() {
        cada("sudoku", 40, |r| {
            let mut t: Vec<u8> = textos(&r.datos["celdas"]).iter().map(|x| x.parse().unwrap()).collect();
            assert_eq!(soluciones(&mut t, 5), 1);
            let s: Vec<u8> = r.respuesta.bytes().map(|b| b - b'0').collect();
            assert!((0..16).all(|i| cabe(&s, i, s[i]) && (t[i] == 0 || t[i] == s[i])));
        });
    }

    #[test]
    fn correcciones_con_margen() {
        let r = generar("colores", 1);
        let mut v: Vec<String> = r.respuesta.split(',').map(String::from).collect();
        v[0] = "9".into();
        assert!(r.corregir(&v.join(",")), "se permite un despiste");
        v[1] = "9".into();
        assert!(!r.corregir(&v.join(",")));
        let r = generar("reflejos", 1);
        assert!(r.corregir("2;460,460,460,460,460") && !r.corregir("0;461,461,461,461,461"));
        assert_eq!(marca(&r, "0;200,210,220,230,241"), Some(220));
        for trampa in ["3;200,200,200,200,200", "0;99,200,200,200,200", "0;200,200", "200,200,200,200,200", "0;200,200,200,200,x"] {
            assert_eq!(marca(&r, trampa), None, "{trampa}");
        }
        let r = generar("parejas", 1);
        assert!(r.corregir("2") && !r.corregir("3"));
        assert_eq!(evaluar(&[2, 3, 4], &['+', '×']), 14);
        assert_eq!(evaluar(&[9, 3, 4, 2], &['−', '+', '×']), 14);
    }
}
