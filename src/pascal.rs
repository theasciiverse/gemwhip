//! Reads the levels straight out of Scott Miller's Pascal source.
//!
//! Every Gemwhip level that has a floor plan is a procedure in the original
//! source (`procedure Level1; begin FP[1]:= '...'; ... end;`), and the
//! random levels are rows of numbers in `Define_Levels` (`DF[3]:= ...`).
//! The ports carry those source files as they are and run the simple
//! statements in them here, so every level is exactly as the source has
//! it. Only the few kinds of statement the level procedures use are
//! understood: assignments (`FP[n]:=`, `DF[n]:=`, `HideStairs:=true`,
//! `Fast:=#234`, `GravRate:=3`) and calls (`Convert_Format`,
//! `MakeFloor(#250,6,7,0,0)`).

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(Vec<u8>),
    Int(i32),
    Bool(bool),
}

impl Value {
    pub fn int(&self) -> i32 {
        match self {
            Value::Int(n) => *n,
            Value::Bool(b) => *b as i32,
            Value::Str(s) => s.first().copied().unwrap_or(0) as i32,
        }
    }
    pub fn bool(&self) -> bool {
        matches!(self, Value::Bool(true))
    }
    pub fn bytes(&self) -> Vec<u8> {
        match self {
            Value::Str(s) => s.clone(),
            Value::Int(n) => vec![*n as u8],
            Value::Bool(_) => vec![],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `name[index] := value` (index for FP and DF rows).
    Assign {
        name: String,
        index: Option<i32>,
        value: Value,
    },
    /// `name(args)` or `name`.
    Call { name: String, args: Vec<Value> },
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(i32),
    Str(Vec<u8>),
    Sym(&'static str),
}

fn tokenize(src: &[u8]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        match c {
            b'{' => {
                while i < src.len() && src[i] != b'}' {
                    i += 1;
                }
                i += 1;
            }
            b'(' if src.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < src.len() && !(src[i] == b'*' && src[i + 1] == b')') {
                    i += 1;
                }
                i += 2;
            }
            b'\'' | b'#' => {
                // a string: quoted parts and #nnn characters run together
                let mut s = Vec::new();
                loop {
                    if src.get(i) == Some(&b'\'') {
                        i += 1;
                        loop {
                            match src.get(i) {
                                None => break,
                                Some(b'\'') if src.get(i + 1) == Some(&b'\'') => {
                                    s.push(b'\'');
                                    i += 2;
                                }
                                Some(b'\'') => {
                                    i += 1;
                                    break;
                                }
                                Some(&b) => {
                                    s.push(b);
                                    i += 1;
                                }
                            }
                        }
                    } else if src.get(i) == Some(&b'#') {
                        i += 1;
                        let st = i;
                        while i < src.len() && src[i].is_ascii_digit() {
                            i += 1;
                        }
                        let n: u32 = std::str::from_utf8(&src[st..i])
                            .ok()
                            .and_then(|t| t.parse().ok())
                            .unwrap_or(0);
                        s.push(n as u8);
                    } else {
                        break;
                    }
                }
                out.push(Tok::Str(s));
            }
            b'0'..=b'9' => {
                let st = i;
                while i < src.len() && src[i].is_ascii_digit() {
                    i += 1;
                }
                let n = std::str::from_utf8(&src[st..i]).unwrap().parse().unwrap_or(0);
                out.push(Tok::Num(n));
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let st = i;
                while i < src.len() && (src[i].is_ascii_alphanumeric() || src[i] == b'_') {
                    i += 1;
                }
                out.push(Tok::Ident(
                    String::from_utf8_lossy(&src[st..i]).to_ascii_lowercase(),
                ));
            }
            b':' if src.get(i + 1) == Some(&b'=') => {
                out.push(Tok::Sym(":="));
                i += 2;
            }
            b';' | b'+' | b'-' | b'(' | b')' | b',' | b'[' | b']' | b'.' | b'=' | b':' => {
                let s: &'static str = match c {
                    b';' => ";",
                    b'+' => "+",
                    b'-' => "-",
                    b'(' => "(",
                    b')' => ")",
                    b',' => ",",
                    b'[' => "[",
                    b']' => "]",
                    b'.' => ".",
                    b'=' => "=",
                    _ => ":",
                };
                out.push(Tok::Sym(s));
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

struct Parser<'a> {
    t: &'a [Tok],
    p: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.p)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.p).cloned();
        self.p += 1;
        t
    }
    fn sym(&mut self, s: &str) -> Result<(), String> {
        match self.next() {
            Some(Tok::Sym(x)) if x == s => Ok(()),
            other => Err(format!("expected {s}, found {other:?}")),
        }
    }
    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(Tok::Sym(x)) if *x == s)
    }

    fn value(&mut self) -> Result<Value, String> {
        let first = self.term()?;
        if let Value::Str(mut s) = first {
            while self.is_sym("+") {
                self.p += 1;
                match self.term()? {
                    Value::Str(t) => s.extend(t),
                    other => return Err(format!("cannot add {other:?} to a string")),
                }
            }
            return Ok(Value::Str(s));
        }
        Ok(first)
    }

    fn term(&mut self) -> Result<Value, String> {
        match self.next() {
            Some(Tok::Str(s)) => Ok(Value::Str(s)),
            Some(Tok::Num(n)) => Ok(Value::Int(n)),
            Some(Tok::Sym("-")) => match self.next() {
                Some(Tok::Num(n)) => Ok(Value::Int(-n)),
                other => Err(format!("expected a number after -, found {other:?}")),
            },
            Some(Tok::Ident(i)) if i == "true" => Ok(Value::Bool(true)),
            Some(Tok::Ident(i)) if i == "false" => Ok(Value::Bool(false)),
            other => Err(format!("expected a value, found {other:?}")),
        }
    }

    fn statements(&mut self) -> Result<Vec<Stmt>, String> {
        let mut out = Vec::new();
        loop {
            match self.next() {
                Some(Tok::Ident(e)) if e == "end" => return Ok(out),
                Some(Tok::Sym(";")) => {}
                Some(Tok::Ident(name)) => {
                    if self.is_sym("[") {
                        self.p += 1;
                        let index = match self.next() {
                            Some(Tok::Num(n)) => n,
                            other => return Err(format!("bad index {other:?}")),
                        };
                        self.sym("]")?;
                        self.sym(":=")?;
                        let value = self.value()?;
                        out.push(Stmt::Assign {
                            name,
                            index: Some(index),
                            value,
                        });
                    } else if self.is_sym(":=") {
                        self.p += 1;
                        let value = self.value()?;
                        out.push(Stmt::Assign {
                            name,
                            index: None,
                            value,
                        });
                    } else if self.is_sym("(") {
                        self.p += 1;
                        let mut args = Vec::new();
                        loop {
                            args.push(self.value()?);
                            if self.is_sym(",") {
                                self.p += 1;
                            } else {
                                break;
                            }
                        }
                        self.sym(")")?;
                        out.push(Stmt::Call { name, args });
                    } else {
                        out.push(Stmt::Call { name, args: vec![] });
                    }
                }
                other => return Err(format!("unexpected {other:?}")),
            }
        }
    }
}

/// Every procedure with a body made only of simple statements, by name in
/// lower case (`level1`, `define_levels`). Procedures with real code in
/// them are skipped.
pub fn procedures(src: &[u8]) -> HashMap<String, Vec<Stmt>> {
    let toks = tokenize(src);
    let mut out = HashMap::new();
    let mut i = 0;
    while i + 3 < toks.len() {
        if let (Tok::Ident(p), Tok::Ident(name), Tok::Sym(";"), Tok::Ident(b)) =
            (&toks[i], &toks[i + 1], &toks[i + 2], &toks[i + 3])
        {
            if p == "procedure" && b == "begin" {
                let mut parser = Parser { t: &toks, p: i + 4 };
                if let Ok(body) = parser.statements() {
                    out.insert(name.clone(), body);
                    i = parser.p;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_level() {
        let src = b"procedure Level9; forward;\n\
            procedure Level9;\n begin\n  FP[1]:= 'ab''c'; {comment ' }\n  Fast:=#234;{or #1}\n  \
            Convert_Format;\n  MakeFloor(#250,6,7,0,0); HideStairs:=true;GravRate:=3;\n end; { Level9 }\n\
            procedure Define_Levels;\n begin\nDF[3]:=\n{ 1 2 }\n' 80'+\n{ x }\n' 9';\n end;";
        let p = procedures(src);
        let l = &p["level9"];
        assert_eq!(
            l[0],
            Stmt::Assign {
                name: "fp".into(),
                index: Some(1),
                value: Value::Str(b"ab'c".to_vec())
            }
        );
        assert_eq!(l[1], Stmt::Assign { name: "fast".into(), index: None, value: Value::Str(vec![234]) });
        assert_eq!(l[2], Stmt::Call { name: "convert_format".into(), args: vec![] });
        assert_eq!(l[3], Stmt::Call {
            name: "makefloor".into(),
            args: vec![Value::Str(vec![250]), Value::Int(6), Value::Int(7), Value::Int(0), Value::Int(0)]
        });
        assert_eq!(l.len(), 6);
        assert_eq!(p["define_levels"][0], Stmt::Assign {
            name: "df".into(),
            index: Some(3),
            value: Value::Str(b" 80 9".to_vec())
        });
    }
}
