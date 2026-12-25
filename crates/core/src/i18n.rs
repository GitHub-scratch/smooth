//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    LANG.store(
        match lang {
            Lang::Pl => 1,
            Lang::Es => 2,
            _ => 0,
        },
        Ordering::Relaxed,
    );
}
pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Pl,
        2 => Lang::Es,
        _ => Lang::En,
    }
}
pub fn polish() -> bool {
    LANG.load(Ordering::Relaxed) == 1
}
pub fn spanish() -> bool {
    LANG.load(Ordering::Relaxed) == 2
}
/// The code of the language for services that know several, such as Open-Meteo.
pub fn code() -> &'static str {
    match lang() {
        Lang::Pl => "pl",
        Lang::Es => "es",
        _ => "en",
    }
}
/// Numbers with a decimal comma: `1,5 GB`.
pub fn decimal_comma() -> bool {
    polish() || spanish()
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

/// Spanish comes built in. An `es.txt` next to the program, if there is one, wins over it: so the
/// words can be changed without building the program again. Each line is `English = Spanish`.
fn es_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| {
        let mut map: HashMap<&'static str, &'static str> = include_str!("es.txt").lines().filter_map(|l| l.split_once(" = ")).collect();
        if let Some(text) = external_es() {
            for (en, es) in text.lines().filter_map(|l| l.split_once(" = ")) {
                map.insert(en, es);
            }
        }
        map
    })
}

/// `es.txt` in the folder of the program. It stays in memory for the rest of the run.
fn external_es() -> Option<&'static str> {
    let path = std::env::current_exe().ok()?.with_file_name("es.txt");
    let text: &'static str = Box::leak(std::fs::read_to_string(path).ok()?.into_boxed_str());
    Some(text.trim_start_matches('\u{feff}'))
}

pub fn tr(en: &'static str) -> &'static str {
    match lang() {
        Lang::Pl => table().get(en).copied().unwrap_or(en),
        Lang::Es => es_table().get(en).copied().unwrap_or(en),
        _ => en,
    }
}
pub fn known(en: &str) -> bool {
    table().contains_key(en)
}

/// `n` of something, with Polish and Spanish plural forms:
/// `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"], ["aplicación", "aplicaciones"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3], es: [&str; 2]) -> String {
    let word = match lang() {
        Lang::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Lang::Es => {
            if n == 1 {
                es[0]
            } else {
                es[1]
            }
        }
        _ => {
            if n == 1 {
                one
            } else {
                many
            }
        }
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const MONTHS_ES_NOM: [&str; 12] = ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ES: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
const SHORT_ES: [&str; 7] = ["lun.", "mar.", "mié.", "jue.", "vie.", "sáb.", "dom."];

pub fn weekday(w: usize) -> &'static str {
    match lang() {
        Lang::Pl => DAYS_PL[w % 7],
        Lang::Es => DAYS_ES[w % 7],
        _ => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match lang() {
        Lang::Pl => SHORT_PL[w % 7],
        Lang::Es => SHORT_ES[w % 7],
        _ => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Pl => MONTHS_PL_NOM[i],
        Lang::Es => MONTHS_ES_NOM[i],
        _ => MONTHS[i],
    }
}
/// Polish and Spanish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `jueves, 24 de diciembre`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Lang::Es => format!("{}, {} de {}", weekday(d.weekday()), d.d, MONTHS_ES[i]),
        _ => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let e = ["archivo", "archivos"];
        let f = |n| plural(n, "file", "files", p, e);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_lang(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_lang(Lang::Es);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "LunesMartesMiércolesJuevesViernesSábadoDomingo");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 archivo", "3 archivos", "5 archivos", "12 archivos", "22 archivos"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "jueves, 24 de diciembre");
        assert_eq!((month(1), month(12), weekday_short(2)), ("Enero", "Diciembre", "mié."));
        set_lang(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
    /// The built-in Spanish has a line for every line of the Polish file, and with the same gaps.
    #[test]
    fn spanish_is_complete() {
        fn read(text: &'static str) -> Vec<(&'static str, &'static str)> {
            text.lines().filter_map(|l| l.split_once(" = ")).collect()
        }
        let (pl, es) = (read(include_str!("pl.txt")), read(include_str!("es.txt")));
        let es: HashMap<_, _> = es.into_iter().collect();
        assert_eq!(es.len(), pl.len());
        for (en, _) in &pl {
            let tr = es.get(en).unwrap_or_else(|| panic!("no Spanish for: {en}"));
            assert_eq!(en.matches("{}").count(), tr.matches("{}").count(), "{en}");
        }
    }
}
