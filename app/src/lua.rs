//! Kleiner Parser für WoW-SavedVariables (Lua-Tabellen-Literale).
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Lv { Nil, B(bool), N(f64), S(String), T(Tab) }

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tab { pub arr: Vec<Lv>, pub map: BTreeMap<String, Lv> }

static NIL: Lv = Lv::Nil;

impl Lv {
    pub fn get(&self, k: &str) -> &Lv { match self { Lv::T(t) => t.map.get(k).unwrap_or(&NIL), _ => &NIL } }
    pub fn idx(&self, i: usize) -> &Lv { match self { Lv::T(t) => t.arr.get(i).unwrap_or(&NIL), _ => &NIL } }
    pub fn path(&self, p: &str) -> &Lv { p.split('.').fold(self, |v, k| v.get(k)) }
    pub fn arr(&self) -> &[Lv] { match self { Lv::T(t) => &t.arr, _ => &[] } }
    /// Einträge einer Tabelle: Array-Teil, sonst die Werte der Map
    pub fn items(&self) -> Vec<&Lv> { match self { Lv::T(t) => if t.arr.is_empty() { t.map.values().collect() } else { t.arr.iter().collect() }, _ => vec![] } }
    pub fn entries(&self) -> Vec<(&str, &Lv)> { match self { Lv::T(t) => t.map.iter().map(|(k, v)| (k.as_str(), v)).collect(), _ => vec![] } }
    pub fn s(&self) -> &str { match self { Lv::S(s) => s, _ => "" } }
    pub fn n(&self) -> f64 { match self { Lv::N(n) => *n, Lv::S(s) => s.parse().unwrap_or(0.0), Lv::B(b) => *b as i32 as f64, _ => 0.0 } }
    pub fn i(&self) -> i64 { self.n() as i64 }
    pub fn b(&self) -> bool { match self { Lv::B(b) => *b, Lv::N(n) => *n != 0.0, _ => false } }
    pub fn is_nil(&self) -> bool { matches!(self, Lv::Nil) }
    pub fn text(&self) -> String { match self { Lv::S(s) => s.clone(), Lv::N(n) => if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") }, Lv::B(b) => b.to_string(), Lv::Nil => String::new(), Lv::T(_) => "{…}".into() } }
}

struct P<'a> { s: &'a [u8], i: usize }

impl<'a> P<'a> {
    fn ws(&mut self) {
        loop {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; }
            if self.s[self.i..].starts_with(b"--") { while self.i < self.s.len() && self.s[self.i] != b'\n' { self.i += 1; } } else { break; }
        }
    }
    fn string(&mut self) -> String {
        let q = self.s[self.i]; self.i += 1;
        let mut out: Vec<u8> = vec![];
        while self.i < self.s.len() && self.s[self.i] != q {
            let c = self.s[self.i];
            if c == b'\\' && self.i + 1 < self.s.len() {
                self.i += 1;
                let e = self.s[self.i];
                match e {
                    b'n' => out.push(b'\n'), b't' => out.push(b'\t'), b'r' => out.push(b'\r'), b'\\' => out.push(b'\\'), b'"' => out.push(b'"'), b'\'' => out.push(b'\''),
                    b'\n' => out.push(b'\n'),
                    d if d.is_ascii_digit() => {
                        let mut v = 0u32; let mut k = 0;
                        while k < 3 && self.i < self.s.len() && self.s[self.i].is_ascii_digit() { v = v * 10 + (self.s[self.i] - b'0') as u32; self.i += 1; k += 1; }
                        out.push(v as u8); continue;
                    }
                    o => out.push(o),
                }
                self.i += 1;
            } else { out.push(c); self.i += 1; }
        }
        self.i += 1;
        String::from_utf8_lossy(&out).into_owned()
    }
    fn value(&mut self) -> Lv {
        self.ws();
        let c = self.s[self.i];
        if c == b'{' { return Lv::T(self.table()); }
        if c == b'"' || c == b'\'' { return Lv::S(self.string()); }
        let start = self.i;
        while self.i < self.s.len() && !b",}]\n\r\t ;".contains(&self.s[self.i]) { self.i += 1; }
        let w = std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
        match w { "true" => Lv::B(true), "false" => Lv::B(false), "nil" => Lv::Nil, _ => w.parse().map(Lv::N).unwrap_or(Lv::Nil) }
    }
    fn table(&mut self) -> Tab {
        self.i += 1;
        let mut t = Tab::default();
        loop {
            self.ws();
            if self.i >= self.s.len() { break; }
            if self.s[self.i] == b'}' { self.i += 1; break; }
            if self.s[self.i] == b'[' {
                self.i += 1; self.ws();
                let k = if self.s[self.i] == b'"' || self.s[self.i] == b'\'' { self.string() } else { let v = self.value(); v.text() };
                self.ws(); if self.s[self.i] == b']' { self.i += 1; }
                self.ws(); if self.s[self.i] == b'=' { self.i += 1; }
                let v = self.value();
                // numerische Schlüssel 1..n in den Array-Teil
                if let Ok(n) = k.parse::<usize>() { if n == t.arr.len() + 1 { t.arr.push(v); self.sep(); continue; } }
                t.map.insert(k, v);
            } else {
                // name = value oder reiner Wert
                let save = self.i;
                let mut j = self.i;
                while j < self.s.len() && (self.s[j].is_ascii_alphanumeric() || self.s[j] == b'_') { j += 1; }
                let mut k2 = j; while k2 < self.s.len() && self.s[k2] == b' ' { k2 += 1; }
                if j > save && k2 < self.s.len() && self.s[k2] == b'=' {
                    let k = String::from_utf8_lossy(&self.s[save..j]).into_owned();
                    self.i = k2 + 1;
                    let v = self.value(); t.map.insert(k, v);
                } else { let v = self.value(); t.arr.push(v); }
            }
            self.sep();
        }
        t
    }
    fn sep(&mut self) { self.ws(); if self.i < self.s.len() && (self.s[self.i] == b',' || self.s[self.i] == b';') { self.i += 1; } }
}

/// Liest alle `Name = {...}`-Zuweisungen einer SavedVariables-Datei
pub fn parse_file(src: &str) -> BTreeMap<String, Lv> {
    let mut out = BTreeMap::new();
    let b = src.as_bytes();
    let mut p = P { s: b, i: 0 };
    while p.i < b.len() {
        p.ws();
        if p.i >= b.len() { break; }
        let start = p.i;
        while p.i < b.len() && (b[p.i].is_ascii_alphanumeric() || b[p.i] == b'_') { p.i += 1; }
        let name = String::from_utf8_lossy(&b[start..p.i]).into_owned();
        p.ws();
        if p.i < b.len() && b[p.i] == b'=' { p.i += 1; let v = p.value(); out.insert(name, v); } else if p.i == start { p.i += 1; }
    }
    out
}
