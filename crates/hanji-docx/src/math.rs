use hanji_core::{Entry, Kind};
use hanji_package::xml::{self, Element, Node as XNode};

pub(crate) const MATH_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";

pub(crate) const DISPLAY: &str = "display";

pub(crate) fn is_math(e: &Entry) -> bool {
    e.kind == Kind::Wrap && e.meta.tag == hanji_core::place::MATH
}

pub(crate) fn shown_display(e: &Entry) -> bool {
    e.meta.aux.iter().any(|a| a == DISPLAY)
}

type Row = Vec<Node>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Accent {
    Hat,
    Bar,
    Vec,
    Dot,
    Ddot,
    Tilde,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    Char(char),
    Frac {
        num: Row,
        den: Row,
        bar: bool,
    },
    Script {
        base: Row,
        sub: Option<Row>,
        sup: Option<Row>,
    },
    Root {
        degree: Option<Row>,
        body: Row,
    },
    Nary {
        op: char,
        sub: Option<Row>,
        sup: Option<Row>,
        body: Row,
    },
    Fenced {
        open: Option<char>,
        close: Option<char>,
        body: Row,
    },
    Func {
        name: String,
        sub: Option<Row>,
        sup: Option<Row>,
        body: Row,
    },
    Accent {
        kind: Accent,
        body: Row,
    },
    Bar {
        top: bool,
        body: Row,
    },
    Matrix(Vec<Vec<Row>>),
}

const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "log", "ln", "lg", "exp", "lim", "max", "min", "det", "sup", "inf", "arg", "deg", "dim", "gcd",
    "Pr",
];

const LIMIT_FUNCS: &[&str] = &["lim", "max", "min", "sup", "inf"];

const NARY: &[(&str, char)] = &[
    ("sum", '∑'),
    ("prod", '∏'),
    ("coprod", '∐'),
    ("int", '∫'),
    ("iint", '∬'),
    ("iiint", '∭'),
    ("oint", '∮'),
    ("bigcup", '⋃'),
    ("bigcap", '⋂'),
];

const ACCENTS: &[(&str, Accent)] = &[
    ("hat", Accent::Hat),
    ("bar", Accent::Bar),
    ("vec", Accent::Vec),
    ("dot", Accent::Dot),
    ("ddot", Accent::Ddot),
    ("tilde", Accent::Tilde),
    ("widehat", Accent::Hat),
    ("overrightarrow", Accent::Vec),
    ("widetilde", Accent::Tilde),
];

const LETTERS: &[(&str, char)] = &[
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("delta", 'δ'),
    ("epsilon", 'ϵ'),
    ("varepsilon", 'ε'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("theta", 'θ'),
    ("vartheta", 'ϑ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("pi", 'π'),
    ("varpi", 'ϖ'),
    ("rho", 'ρ'),
    ("varrho", 'ϱ'),
    ("sigma", 'σ'),
    ("varsigma", 'ς'),
    ("tau", 'τ'),
    ("upsilon", 'υ'),
    ("phi", 'ϕ'),
    ("varphi", 'φ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("omega", 'ω'),
    ("Gamma", 'Γ'),
    ("Delta", 'Δ'),
    ("Theta", 'Θ'),
    ("Lambda", 'Λ'),
    ("Xi", 'Ξ'),
    ("Pi", 'Π'),
    ("Sigma", 'Σ'),
    ("Upsilon", 'Υ'),
    ("Phi", 'Φ'),
    ("Psi", 'Ψ'),
    ("Omega", 'Ω'),
    ("pm", '±'),
    ("mp", '∓'),
    ("times", '×'),
    ("cdot", '⋅'),
    ("div", '÷'),
    ("ast", '∗'),
    ("le", '≤'),
    ("leq", '≤'),
    ("ge", '≥'),
    ("geq", '≥'),
    ("ne", '≠'),
    ("neq", '≠'),
    ("approx", '≈'),
    ("equiv", '≡'),
    ("sim", '∼'),
    ("simeq", '≃'),
    ("cong", '≅'),
    ("propto", '∝'),
    ("infty", '∞'),
    ("partial", '∂'),
    ("nabla", '∇'),
    ("to", '→'),
    ("rightarrow", '→'),
    ("leftarrow", '←'),
    ("gets", '←'),
    ("leftrightarrow", '↔'),
    ("Rightarrow", '⇒'),
    ("implies", '⇒'),
    ("Leftarrow", '⇐'),
    ("Leftrightarrow", '⇔'),
    ("iff", '⇔'),
    ("mapsto", '↦'),
    ("in", '∈'),
    ("notin", '∉'),
    ("ni", '∋'),
    ("subset", '⊂'),
    ("supset", '⊃'),
    ("subseteq", '⊆'),
    ("supseteq", '⊇'),
    ("cup", '∪'),
    ("cap", '∩'),
    ("emptyset", '∅'),
    ("varnothing", '∅'),
    ("forall", '∀'),
    ("exists", '∃'),
    ("neg", '¬'),
    ("land", '∧'),
    ("wedge", '∧'),
    ("lor", '∨'),
    ("vee", '∨'),
    ("cdots", '⋯'),
    ("ldots", '…'),
    ("dots", '…'),
    ("vdots", '⋮'),
    ("ddots", '⋱'),
    ("circ", '∘'),
    ("prime", '′'),
    ("ell", 'ℓ'),
    ("hbar", 'ℏ'),
    ("angle", '∠'),
    ("perp", '⊥'),
    ("parallel", '∥'),
    ("degree", '°'),
    ("ll", '≪'),
    ("gg", '≫'),
    ("mid", '∣'),
    ("star", '⋆'),
    ("bullet", '∙'),
    ("therefore", '∴'),
    ("because", '∵'),
    ("lt", '<'),
    ("gt", '>'),
    ("colon", ':'),
];

const ESCAPED: &[char] = &['#', '%', '&', '_'];

const SPACES: &[&str] = &[",", ";", ":", "!", " ", "quad", "qquad"];

const IGNORED: &[&str] = &[
    "limits",
    "nolimits",
    "displaystyle",
    "textstyle",
    "big",
    "Big",
    "bigg",
    "Bigg",
    "bigl",
    "bigr",
    "Bigl",
    "Bigr",
    "biggl",
    "biggr",
    "Biggl",
    "Biggr",
];

const FENCES: &[(&str, &str, char, char)] = &[
    ("\\{", "\\}", '{', '}'),
    ("\\langle", "\\rangle", '⟨', '⟩'),
    ("\\lfloor", "\\rfloor", '⌊', '⌋'),
    ("\\lceil", "\\rceil", '⌈', '⌉'),
    ("\\lvert", "\\rvert", '|', '|'),
    ("\\lVert", "\\rVert", '‖', '‖'),
    ("\\|", "\\|", '‖', '‖'),
    ("\\Vert", "\\Vert", '‖', '‖'),
    ("\\vert", "\\vert", '|', '|'),
];

const SIZED: &[(&str, Option<char>)] = &[
    ("(", Some('(')),
    (")", Some(')')),
    ("[", Some('[')),
    ("]", Some(']')),
    ("|", Some('|')),
    (".", None),
    ("\\{", Some('{')),
    ("\\}", Some('}')),
    ("\\|", Some('‖')),
    ("\\langle", Some('⟨')),
    ("\\rangle", Some('⟩')),
    ("\\lfloor", Some('⌊')),
    ("\\rfloor", Some('⌋')),
    ("\\lceil", Some('⌈')),
    ("\\rceil", Some('⌉')),
    ("\\vert", Some('|')),
    ("\\Vert", Some('‖')),
    ("\\lvert", Some('|')),
    ("\\rvert", Some('|')),
    ("\\lVert", Some('‖')),
    ("\\rVert", Some('‖')),
];

const MATRICES: &[(&str, Option<(char, char)>)] = &[
    ("matrix", None),
    ("pmatrix", Some(('(', ')'))),
    ("bmatrix", Some(('[', ']'))),
    ("Bmatrix", Some(('{', '}'))),
    ("vmatrix", Some(('|', '|'))),
    ("Vmatrix", Some(('‖', '‖'))),
];

const OPERATORS: &str = "+-=<>,;:*/±∓×⋅·÷≠≤≥≈≡∼≃≅∝→←↔⇒⇐⇔↦∈∉∋⊂⊃⊆⊇∪∩∧∨∣∗∘−≪≫⊥∥";

const OTHER_NOTATION: &str = "√∛∜▒■¦〖〗┬┴▁¯\u{2061}∑∏∐∫∬∭∮⋃⋂";

const SUBSET: &str = "fractions (\\frac, \\binom), superscripts and subscripts, roots (\\sqrt), sums, products and integrals, brackets, Greek letters and symbols, functions (\\sin, \\log, \\lim …), accents (\\hat, \\bar, \\vec, \\dot, \\ddot, \\tilde, \\overline) and matrices (pmatrix, bmatrix, vmatrix, matrix)";

fn is_operator(n: &Node) -> bool {
    matches!(n, Node::Char(c) if OPERATORS.contains(*c))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    Cmd(String),
    Ch(char),
}

impl Tok {
    fn key(&self) -> String {
        match self {
            Tok::Cmd(c) => format!("\\{c}"),
            Tok::Ch(c) => c.to_string(),
        }
    }
}

fn tokens(s: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > i + 1 {
                out.push(Tok::Cmd(chars[i + 1..j].iter().collect()));
                i = j;
                continue;
            }
            match chars.get(i + 1) {
                Some(n) => out.push(Tok::Cmd(n.to_string())),
                None => return Err("a lone \\ ends the equation".into()),
            }
            i += 2;
            continue;
        }
        if !c.is_whitespace() {
            out.push(Tok::Ch(c));
        }
        i += 1;
    }
    Ok(out)
}

enum Item {
    Node(Node),
    Group(Row),
    Pending {
        op: Pend,
        sub: Option<Row>,
        sup: Option<Row>,
    },
}

#[derive(Clone)]
enum Pend {
    Nary(char),
    Func(String),
}

fn complete(op: Pend, sub: Option<Row>, sup: Option<Row>, body: Row) -> Node {
    match op {
        Pend::Nary(op) => Node::Nary { op, sub, sup, body },
        Pend::Func(name) => Node::Func {
            name,
            sub,
            sup,
            body,
        },
    }
}

struct Parser {
    toks: Vec<Tok>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i)
    }

    fn peek_key(&self) -> Option<String> {
        self.peek().map(Tok::key)
    }

    fn row(&mut self, stops: &[&str]) -> Result<Row, String> {
        let mut items: Vec<Item> = vec![];
        while let Some(t) = self.peek().cloned() {
            if stops.contains(&t.key().as_str()) {
                break;
            }
            match &t {
                Tok::Ch(c @ ('^' | '_')) => {
                    self.i += 1;
                    self.script(&mut items, *c)?;
                }
                Tok::Ch('{') => {
                    self.i += 1;
                    let r = self.row(&["}"])?;
                    self.close("}", "{")?;
                    match items.pop() {
                        Some(Item::Pending { op, sub, sup }) => {
                            items.push(Item::Node(complete(op, sub, sup, r)))
                        }
                        Some(other) => {
                            items.push(other);
                            items.push(Item::Group(r));
                        }
                        None => items.push(Item::Group(r)),
                    }
                }
                Tok::Ch('}') => return Err("\"}\" closes no \"{\"".into()),
                Tok::Ch(c @ (')' | ']')) => {
                    return Err(format!("\"{c}\" closes no bracket: brackets come in pairs"))
                }
                Tok::Ch('&') => return Err("\"&\" separates the cells of a matrix only".into()),
                Tok::Cmd(c) if c == "\\" => {
                    return Err(
                        "\"\\\\\" separates the rows of a matrix only: an equation has one line"
                            .into(),
                    )
                }
                Tok::Cmd(c) if c == "right" => return Err("\\right closes no \\left".into()),
                Tok::Cmd(c) if c == "end" => return Err("\\end closes no \\begin".into()),
                _ => {
                    if let Some(item) = self.atom()? {
                        items.push(item);
                    }
                }
            }
        }
        Ok(build(items))
    }

    fn close(&mut self, key: &str, opener: &str) -> Result<(), String> {
        if self.peek_key().as_deref() != Some(key) {
            return Err(format!("\"{opener}\" is not closed"));
        }
        self.i += 1;
        Ok(())
    }

    fn script(&mut self, items: &mut Vec<Item>, which: char) -> Result<(), String> {
        let sup = which == '^';
        let name = if sup { "superscript" } else { "subscript" };
        match self.peek() {
            None => return Err(format!("\"{which}\" has nothing after it")),
            Some(Tok::Ch(c @ ('^' | '_'))) => {
                return Err(format!("\"{which}{c}\": a {name} needs its argument"))
            }
            _ => {}
        }
        let arg = self.arg()?;
        match items.pop() {
            Some(Item::Pending { op, sub: s, sup: p }) => {
                let (s, p) = if sup {
                    if p.is_some() {
                        return Err(format!("double {name}: the operator already has one"));
                    }
                    (s, Some(arg))
                } else {
                    if s.is_some() {
                        return Err(format!("double {name}: the operator already has one"));
                    }
                    (Some(arg), p)
                };
                items.push(Item::Pending { op, sub: s, sup: p });
            }
            Some(Item::Node(Node::Script {
                base,
                sub: s,
                sup: p,
            })) => {
                let taken = if sup { p.is_some() } else { s.is_some() };
                if taken {
                    return Err(format!("double {name}: put braces around the base first"));
                }
                let (s, p) = if sup { (s, Some(arg)) } else { (Some(arg), p) };
                items.push(Item::Node(Node::Script {
                    base,
                    sub: s,
                    sup: p,
                }));
            }
            other => {
                let base = match other {
                    Some(Item::Node(n)) => vec![n],
                    Some(Item::Group(r)) => r,
                    _ => vec![],
                };
                let (s, p) = if sup {
                    (None, Some(arg))
                } else {
                    (Some(arg), None)
                };
                items.push(Item::Node(Node::Script {
                    base,
                    sub: s,
                    sup: p,
                }));
            }
        }
        Ok(())
    }

    fn arg(&mut self) -> Result<Row, String> {
        let Some(t) = self.peek().cloned() else {
            return Err("a command is missing its argument at the end".into());
        };
        match &t {
            Tok::Ch('{') => {
                self.i += 1;
                let r = self.row(&["}"])?;
                self.close("}", "{")?;
                Ok(r)
            }
            Tok::Ch(c @ ('}' | '&' | '^' | '_')) => {
                Err(format!("an argument is missing before \"{c}\""))
            }
            Tok::Cmd(c) if matches!(c.as_str(), "right" | "end" | "\\") => {
                Err(format!("an argument is missing before \"\\{c}\""))
            }
            _ => match self.atom()? {
                Some(Item::Node(n)) => Ok(vec![n]),
                Some(Item::Group(r)) => Ok(r),
                Some(Item::Pending { op, sub, sup }) => Ok(vec![complete(op, sub, sup, vec![])]),
                None => Ok(vec![]),
            },
        }
    }

    fn find_close(&self, opener: &str, closer: &str) -> Option<usize> {
        let mut depth = 0;
        let mut brace = 0;
        for k in self.i + 1..self.toks.len() {
            let key = self.toks[k].key();
            if key == "{" {
                brace += 1;
            } else if key == "}" {
                if brace == 0 {
                    return None;
                }
                brace -= 1;
            } else if brace == 0 {
                if matches!(key.as_str(), "&" | "\\\\" | "\\right" | "\\end") {
                    return None;
                }
                if key == opener && opener != closer {
                    depth += 1;
                } else if key == closer {
                    if depth == 0 {
                        return Some(k);
                    }
                    depth -= 1;
                }
            }
        }
        None
    }

    fn fenced(
        &mut self,
        opener: &str,
        closer: &str,
        open: char,
        close: char,
    ) -> Result<Item, String> {
        if self.find_close(opener, closer).is_none() {
            if opener == closer {
                self.i += 1;
                return Ok(Item::Node(Node::Char(open)));
            }
            return Err(format!(
                "\"{opener}\" is not closed: brackets come in pairs (write \\left{opener} … \\right. for one alone)"
            ));
        }
        self.i += 1;
        let body = self.row(&[closer])?;
        self.i += 1;
        Ok(Item::Node(Node::Fenced {
            open: Some(open),
            close: Some(close),
            body,
        }))
    }

    fn sized(&mut self, what: &str) -> Result<Option<char>, String> {
        let Some(t) = self.peek() else {
            return Err(format!("\\{what} needs a bracket after it"));
        };
        let key = t.key();
        match SIZED.iter().find(|s| s.0 == key) {
            Some(s) => {
                self.i += 1;
                Ok(s.1)
            }
            None => Err(format!("\\{what} needs a bracket after it, not \"{key}\"")),
        }
    }

    fn atom(&mut self) -> Result<Option<Item>, String> {
        let Some(t) = self.peek().cloned() else {
            return Ok(None);
        };
        match t {
            Tok::Ch(c) => self.char_atom(c),
            Tok::Cmd(c) => {
                self.i += 1;
                self.command(&c)
            }
        }
    }

    fn char_atom(&mut self, c: char) -> Result<Option<Item>, String> {
        match c {
            '{' => {
                self.i += 1;
                let r = self.row(&["}"])?;
                self.close("}", "{")?;
                Ok(Some(Item::Group(r)))
            }
            '(' => self.fenced("(", ")", '(', ')').map(Some),
            '[' => self.fenced("[", "]", '[', ']').map(Some),
            '|' => self.fenced("|", "|", '|', '|').map(Some),
            '$' => Err(DOLLAR.into()),
            '#' | '%' => Err(format!("\"{c}\" is written \\{c}")),
            '\'' => {
                self.i += 1;
                Ok(Some(Item::Node(Node::Char('′'))))
            }
            '~' => {
                self.i += 1;
                Ok(None)
            }
            _ if OTHER_NOTATION.contains(c) || is_combining(c) => Err(format!(
                "\"{c}\" is not LaTeX: write fractions, roots, sums and accents as commands (\\frac, \\sqrt, \\sum, \\hat …)"
            )),
            _ => {
                self.i += 1;
                Ok(Some(Item::Node(Node::Char(c))))
            }
        }
    }

    fn command(&mut self, c: &str) -> Result<Option<Item>, String> {
        let node = |n: Node| Ok(Some(Item::Node(n)));
        match c {
            "frac" | "dfrac" | "tfrac" => {
                let num = self.arg()?;
                let den = self.arg()?;
                return node(Node::Frac {
                    num,
                    den,
                    bar: true,
                });
            }
            "binom" | "dbinom" | "tbinom" => {
                let num = self.arg()?;
                let den = self.arg()?;
                return node(Node::Fenced {
                    open: Some('('),
                    close: Some(')'),
                    body: vec![Node::Frac {
                        num,
                        den,
                        bar: false,
                    }],
                });
            }
            "sqrt" => {
                let degree = if self.peek() == Some(&Tok::Ch('[')) {
                    self.i += 1;
                    let d = self.row(&["]"])?;
                    self.close("]", "[")?;
                    Some(d)
                } else {
                    None
                };
                let body = self.arg()?;
                return node(Node::Root { degree, body });
            }
            "overline" => {
                let body = self.arg()?;
                return node(Node::Bar { top: true, body });
            }
            "underline" => {
                let body = self.arg()?;
                return node(Node::Bar { top: false, body });
            }
            "left" => {
                let open = self.sized("left")?;
                let body = self.row(&["\\right"])?;
                if self.peek().is_none() {
                    return Err("\\left without its \\right".into());
                }
                self.i += 1;
                let close = self.sized("right")?;
                return node(Node::Fenced { open, close, body });
            }
            "begin" => return self.env().map(|n| Some(Item::Node(n))),
            "operatorname" => {
                let name = self.word("operatorname")?;
                return match FUNCS.iter().find(|f| **f == name) {
                    Some(f) => Ok(Some(Item::Pending {
                        op: Pend::Func(f.to_string()),
                        sub: None,
                        sup: None,
                    })),
                    None => Err(format!(
                        "\\operatorname{{{name}}} is not one of the functions a Word equation names: {}",
                        FUNCS.join(", ")
                    )),
                };
            }
            "$" => return Err(DOLLAR.into()),
            _ => {}
        }
        if let Some((_, op)) = NARY.iter().find(|n| n.0 == c) {
            return Ok(Some(Item::Pending {
                op: Pend::Nary(*op),
                sub: None,
                sup: None,
            }));
        }
        if let Some(f) = FUNCS.iter().find(|f| **f == c) {
            return Ok(Some(Item::Pending {
                op: Pend::Func(f.to_string()),
                sub: None,
                sup: None,
            }));
        }
        if let Some((_, kind)) = ACCENTS.iter().find(|a| a.0 == c) {
            let body = self.arg()?;
            return node(Node::Accent { kind: *kind, body });
        }
        if let Some((_, ch)) = LETTERS.iter().find(|l| l.0 == c) {
            return node(Node::Char(*ch));
        }
        if SPACES.contains(&c) || IGNORED.contains(&c) {
            return Ok(None);
        }
        let mut cs = c.chars();
        if let (Some(ch), None) = (cs.next(), cs.next()) {
            if ESCAPED.contains(&ch) {
                return node(Node::Char(ch));
            }
        }
        let key = format!("\\{c}");
        if let Some(f) = FENCES.iter().find(|f| f.0 == key) {
            self.i -= 1;
            return self.fenced(f.0, f.1, f.2, f.3).map(Some);
        }
        if FENCES.iter().any(|f| f.1 == key) {
            return Err(format!("{key} closes nothing: brackets come in pairs"));
        }
        if c == "middle" {
            return Err(format!(
                "\\middle is not in what a Word equation holds; it holds {SUBSET}"
            ));
        }
        if c.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return Err(format!(
                "\\{c} is not in what a Word equation holds; it holds {SUBSET}"
            ));
        }
        Err(format!("\\{c} is not a command a Word equation reads"))
    }

    fn word(&mut self, what: &str) -> Result<String, String> {
        if self.peek() != Some(&Tok::Ch('{')) {
            return Err(format!("\\{what}{{…}} takes its name in braces"));
        }
        let mut k = self.i + 1;
        let mut s = String::new();
        while let Some(t) = self.toks.get(k) {
            match t {
                Tok::Ch('}') => {
                    self.i = k + 1;
                    return Ok(s);
                }
                Tok::Ch(c) => s.push(*c),
                Tok::Cmd(c) => {
                    s.push('\\');
                    s.push_str(c);
                }
            }
            k += 1;
        }
        Err(format!("\\{what}{{ is not closed"))
    }

    fn env(&mut self) -> Result<Node, String> {
        let name = self.word("begin")?;
        let Some((_, fence)) = MATRICES.iter().find(|m| m.0 == name) else {
            return Err(format!(
                "\\begin{{{name}}} is not in what a Word equation holds: its environments are the matrices ({})",
                MATRICES
                    .iter()
                    .map(|m| m.0)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        };
        let mut rows: Vec<Vec<Row>> = vec![];
        let mut cells: Vec<Row> = vec![];
        loop {
            let cell = self.row(&["&", "\\\\", "\\end"])?;
            cells.push(cell);
            let Some(t) = self.peek().cloned() else {
                return Err(format!("\\begin{{{name}}} without its \\end{{{name}}}"));
            };
            self.i += 1;
            match t.key().as_str() {
                "&" => continue,
                "\\\\" => {
                    rows.push(std::mem::take(&mut cells));
                    if self.peek_key().as_deref() == Some("\\end") {
                        self.i += 1;
                        break;
                    }
                }
                _ => {
                    rows.push(std::mem::take(&mut cells));
                    break;
                }
            }
        }
        let end = self.word("end")?;
        if end != name {
            return Err(format!("\\begin{{{name}}} is closed by \\end{{{end}}}"));
        }
        while rows.last().is_some_and(|r| r.iter().all(|c| c.is_empty())) {
            rows.pop();
        }
        if rows.is_empty() {
            return Err(format!("\\begin{{{name}}} holds no cells"));
        }
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        for r in &mut rows {
            r.resize(width, vec![]);
        }
        let m = Node::Matrix(rows);
        Ok(match fence {
            Some((o, c)) => Node::Fenced {
                open: Some(*o),
                close: Some(*c),
                body: vec![m],
            },
            None => m,
        })
    }
}

const DOLLAR: &str = "an equation cannot hold \"$\": write money as text outside the equation";

fn is_combining(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c) || ('\u{20D0}'..='\u{20FF}').contains(&c)
}

fn build(items: Vec<Item>) -> Row {
    let mut rev: Vec<Node> = vec![];
    for item in items.into_iter().rev() {
        match item {
            Item::Node(n) => rev.push(n),
            Item::Group(r) => rev.extend(r.into_iter().rev()),
            Item::Pending { op, sub, sup } => {
                let mut body = vec![];
                while rev.last().is_some_and(|n| !is_operator(n)) {
                    body.push(rev.pop().expect("checked above"));
                }
                rev.push(complete(op, sub, sup, body));
            }
        }
    }
    rev.reverse();
    rev
}

fn parse(latex: &str) -> Result<Row, String> {
    let mut p = Parser {
        toks: tokens(latex)?,
        i: 0,
    };
    let row = p.row(&[])?;
    if let Some(t) = p.peek() {
        return Err(format!("\"{}\" closes nothing", t.key()));
    }
    Ok(row)
}

pub(crate) fn check(latex: &str) -> Result<(), String> {
    tree(latex).map(|_| ())
}

fn canonical(latex: &str) -> Option<String> {
    write(&tree(latex).ok()?)
}

pub(crate) fn canonicalize(blocks: &mut [hanji_core::Block]) {
    use hanji_format::{Atom, Cell, Inline, Marks};
    let fix = |content: &mut Inline| {
        for u in &mut content.units {
            if let Atom::Math(body) = &mut u.atom {
                if let Some(c) = canonical(body) {
                    *body = c;
                }
                u.marks = Marks::NONE;
            }
        }
    };
    for b in blocks {
        match b {
            hanji_core::Block::Para(p) => fix(&mut p.content),
            hanji_core::Block::Table(t) => {
                for row in &mut t.rows {
                    for c in row {
                        if let Cell::Text(ps) = c {
                            for p in ps {
                                fix(&mut p.content);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn tree(latex: &str) -> Result<Row, String> {
    if latex.contains('$') {
        return Err(DOLLAR.into());
    }
    let row = parse(latex)?;
    if row.is_empty() {
        return Err("the equation is empty: write its body, or delete the $…$".into());
    }
    Ok(row)
}

struct Writer {
    out: String,
}

impl Writer {
    fn push(&mut self, s: &str) {
        let needs_space = s.starts_with(|c: char| c.is_ascii_alphabetic()) && {
            let tail: String = self
                .out
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect();
            !tail.is_empty() && self.out[..self.out.len() - tail.len()].ends_with('\\')
        };
        if needs_space {
            self.out.push(' ');
        }
        self.out.push_str(s);
    }

    fn row(&mut self, row: &[Node]) -> Option<()> {
        for (k, n) in row.iter().enumerate() {
            self.node(n, row.get(k + 1))?;
        }
        Some(())
    }

    fn group(&mut self, row: &[Node]) -> Option<()> {
        self.push("{");
        self.row(row)?;
        self.push("}");
        Some(())
    }

    fn script_arg(&mut self, row: &[Node]) -> Option<()> {
        match row {
            [Node::Char(c)] if c.is_ascii_alphanumeric() => {
                self.push(&c.to_string());
                Some(())
            }
            _ => self.group(row),
        }
    }

    fn scripts(&mut self, sub: &Option<Row>, sup: &Option<Row>, braced: bool) -> Option<()> {
        if let Some(s) = sub {
            self.push("_");
            if braced {
                self.group(s)?;
            } else {
                self.script_arg(s)?;
            }
        }
        if let Some(s) = sup {
            self.push("^");
            if braced {
                self.group(s)?;
            } else {
                self.script_arg(s)?;
            }
        }
        Some(())
    }

    fn operand(&mut self, body: &[Node], next: Option<&Node>, spaced: bool) -> Option<()> {
        let open_next = next.is_some_and(|n| !is_operator(n));
        if body.is_empty() {
            if open_next {
                self.push("{}");
            }
            return Some(());
        }
        let mut probe = Writer { out: String::new() };
        probe.row(body)?;
        let brace = open_next || body.iter().any(is_operator) || probe.out.starts_with('{');
        if brace {
            self.group(body)
        } else {
            if spaced && probe.out.starts_with(|c: char| c.is_ascii_alphanumeric()) {
                self.out.push(' ');
            }
            self.push(&probe.out);
            Some(())
        }
    }

    fn node(&mut self, n: &Node, next: Option<&Node>) -> Option<()> {
        match n {
            Node::Char(c) => self.push(&char_latex(*c)?),
            Node::Frac {
                num,
                den,
                bar: true,
            } => {
                self.push("\\frac");
                self.group(num)?;
                self.group(den)?;
            }
            Node::Frac { bar: false, .. } => return None,
            Node::Script { base, sub, sup } => {
                let atomic = matches!(
                    base.as_slice(),
                    [Node::Char(_)
                        | Node::Frac { .. }
                        | Node::Root { .. }
                        | Node::Fenced { .. }
                        | Node::Accent { .. }
                        | Node::Bar { .. }
                        | Node::Matrix(_)]
                );
                if atomic {
                    self.node(&base[0], None)?;
                } else {
                    self.group(base)?;
                }
                self.scripts(sub, sup, false)?;
            }
            Node::Root { degree, body } => {
                self.push("\\sqrt");
                if let Some(d) = degree {
                    self.push("[");
                    self.row(d)?;
                    self.push("]");
                }
                self.group(body)?;
            }
            Node::Nary { op, sub, sup, body } => {
                let name = NARY.iter().find(|x| x.1 == *op)?.0;
                self.push(&format!("\\{name}"));
                self.scripts(sub, sup, true)?;
                self.operand(body, next, false)?;
            }
            Node::Func {
                name,
                sub,
                sup,
                body,
            } => {
                self.push(&format!("\\{name}"));
                self.scripts(sub, sup, false)?;
                self.operand(body, next, sub.is_some() || sup.is_some())?;
            }
            Node::Fenced { open, close, body } => self.fenced(*open, *close, body)?,
            Node::Accent { kind, body } => {
                let name = ACCENTS.iter().find(|a| a.1 == *kind)?.0;
                self.push(&format!("\\{name}"));
                self.group(body)?;
            }
            Node::Bar { top, body } => {
                self.push(if *top { "\\overline" } else { "\\underline" });
                self.group(body)?;
            }
            Node::Matrix(rows) => self.matrix("matrix", rows)?,
        }
        Some(())
    }

    fn matrix(&mut self, env: &str, rows: &[Vec<Row>]) -> Option<()> {
        self.push(&format!("\\begin{{{env}}}"));
        for (k, r) in rows.iter().enumerate() {
            if k > 0 {
                self.push("\\\\");
            }
            for (j, c) in r.iter().enumerate() {
                if j > 0 {
                    self.push("&");
                }
                self.row(c)?;
            }
        }
        self.push(&format!("\\end{{{env}}}"));
        Some(())
    }

    fn fenced(&mut self, open: Option<char>, close: Option<char>, body: &[Node]) -> Option<()> {
        if let (
            [Node::Frac {
                num,
                den,
                bar: false,
            }],
            Some('('),
            Some(')'),
        ) = (body, open, close)
        {
            self.push("\\binom");
            self.group(num)?;
            return self.group(den);
        }
        if let ([Node::Matrix(rows)], Some(o), Some(c)) = (body, open, close) {
            if let Some((env, _)) = MATRICES.iter().find(|m| m.1 == Some((o, c))) {
                return self.matrix(env, rows);
            }
        }
        let plain = match (open, close) {
            (Some('('), Some(')')) => Some(("(", ")")),
            (Some('['), Some(']')) => Some(("[", "]")),
            (Some('|'), Some('|')) => Some(("|", "|")),
            (Some('{'), Some('}')) => Some(("\\{", "\\}")),
            (Some('‖'), Some('‖')) => Some(("\\|", "\\|")),
            (Some('⟨'), Some('⟩')) => Some(("\\langle", "\\rangle")),
            (Some('⌊'), Some('⌋')) => Some(("\\lfloor", "\\rfloor")),
            (Some('⌈'), Some('⌉')) => Some(("\\lceil", "\\rceil")),
            _ => None,
        };
        let tall = body
            .iter()
            .any(|n| matches!(n, Node::Frac { .. } | Node::Nary { .. } | Node::Matrix(_)));
        match plain {
            Some((o, c)) if !tall => {
                self.push(o);
                self.row(body)?;
                self.push(c);
            }
            _ => {
                let side = |c: Option<char>| match c {
                    None => Some("."),
                    Some(_) => sized_latex(c),
                };
                self.push("\\left");
                self.push(side(open)?);
                self.row(body)?;
                self.push("\\right");
                self.push(side(close)?);
            }
        }
        Some(())
    }
}

fn sized_latex(c: Option<char>) -> Option<&'static str> {
    Some(match c? {
        '{' => "\\{",
        '}' => "\\}",
        '‖' => "\\|",
        '⟨' => "\\langle",
        '⟩' => "\\rangle",
        '⌊' => "\\lfloor",
        '⌋' => "\\rfloor",
        '⌈' => "\\lceil",
        '⌉' => "\\rceil",
        '(' => "(",
        ')' => ")",
        '[' => "[",
        ']' => "]",
        '|' => "|",
        _ => return None,
    })
}

fn char_latex(c: char) -> Option<String> {
    if c.is_ascii_alphanumeric() || "+-=<>/*!?.,;:|()[]@\"".contains(c) {
        return Some(c.to_string());
    }
    if ESCAPED.contains(&c) {
        return Some(format!("\\{c}"));
    }
    if c == '′' {
        return Some("'".into());
    }
    if c.is_ascii() || c.is_whitespace() || c.is_control() {
        return None;
    }
    if let Some((name, _)) = LETTERS.iter().find(|l| l.1 == c) {
        return Some(format!("\\{name}"));
    }
    Some(c.to_string())
}

fn write(row: &[Node]) -> Option<String> {
    let mut w = Writer { out: String::new() };
    w.row(row)?;
    Some(w.out)
}

pub(crate) fn latex_of(el: &Element) -> Option<String> {
    let math = match el.name.as_str() {
        "m:oMath" => el,
        "m:oMathPara" => {
            let mut maths = vec![];
            for c in el.elements() {
                match c.name.as_str() {
                    "m:oMathParaPr" if pr_ok(c, &["m:jc"]) => {}
                    "m:oMath" => maths.push(c),
                    _ => return None,
                }
            }
            if el.children.iter().any(stray_text) || maths.len() != 1 {
                return None;
            }
            maths[0]
        }
        _ => return None,
    };
    let row = read_row(math)?;
    if row.is_empty() {
        return None;
    }
    let latex = write(&row)?;
    (parse(&latex).ok()? == row).then_some(latex)
}

fn stray_text(n: &XNode) -> bool {
    match n {
        XNode::Text(t) => !t.trim().is_empty(),
        XNode::CData(_) => true,
        _ => false,
    }
}

fn on(e: Option<&Element>) -> bool {
    e.is_some_and(|e| !matches!(e.get("m:val").as_deref(), Some("0" | "off" | "false")))
}

fn val(pr: Option<&Element>, name: &str) -> Option<String> {
    pr.and_then(|p| p.child(name))
        .map(|c| c.get("m:val").unwrap_or_default())
}

fn rpr_ok(rpr: &Element) -> bool {
    rpr.elements().all(|c| {
        matches!(
            c.name.as_str(),
            "w:rFonts" | "w:i" | "w:iCs" | "w:lang" | "w:noProof"
        )
    }) && !rpr.children.iter().any(stray_text)
}

fn ctrl_ok(c: &Element) -> bool {
    c.elements().all(|r| r.is("w:rPr") && rpr_ok(r)) && !c.children.iter().any(stray_text)
}

fn pr_ok(pr: &Element, allowed: &[&str]) -> bool {
    !pr.children.iter().any(stray_text)
        && pr.elements().all(|c| {
            if c.is("m:ctrlPr") {
                ctrl_ok(c)
            } else {
                allowed.contains(&c.name.as_str())
            }
        })
}

fn parts<'a>(
    el: &'a Element,
    pr: &str,
    allowed: &[&str],
    args: &[&str],
) -> Option<(Option<&'a Element>, Vec<&'a Element>)> {
    if el.children.iter().any(stray_text) {
        return None;
    }
    let mut p = None;
    let mut found: Vec<Option<&Element>> = vec![None; args.len()];
    for c in el.elements() {
        if c.name == pr {
            if p.is_some() || !pr_ok(c, allowed) {
                return None;
            }
            p = Some(c);
            continue;
        }
        let k = args.iter().position(|a| *a == c.name)?;
        if found[k].is_some() {
            return None;
        }
        found[k] = Some(c);
    }
    let found: Option<Vec<&Element>> = found.into_iter().collect();
    Some((p, found?))
}

fn read_row(el: &Element) -> Option<Row> {
    let mut out = vec![];
    for n in &el.children {
        match n {
            XNode::El(c) => read_node(c, &mut out)?,
            XNode::Text(t) if t.trim().is_empty() => {}
            XNode::Comment(_) | XNode::Pi(_) => {}
            _ => return None,
        }
    }
    Some(out)
}

fn run_text(r: &Element, upright: bool) -> Option<String> {
    let mut s = String::new();
    let mut plain = false;
    for n in &r.children {
        match n {
            XNode::El(c) => match c.name.as_str() {
                "w:rPr" if rpr_ok(c) => {}
                "m:rPr" => {
                    let ok = c.elements().count() == 1
                        && c.child("m:sty").and_then(|s| s.get("m:val")).as_deref() == Some("p")
                        && !c.children.iter().any(stray_text);
                    if !ok {
                        return None;
                    }
                    plain = true;
                }
                "m:t" => {
                    if c.has_elements() {
                        return None;
                    }
                    s.push_str(&c.text_of(&["m:t"]));
                }
                _ => return None,
            },
            XNode::Text(t) if t.trim().is_empty() => {}
            _ => return None,
        }
    }
    (plain == upright).then_some(s)
}

fn read_node(c: &Element, out: &mut Row) -> Option<()> {
    let row = |e: &Element| read_row(e);
    match c.name.as_str() {
        "m:r" => {
            for ch in run_text(c, false)?.chars() {
                if ch.is_whitespace() || ch.is_control() {
                    return None;
                }
                out.push(Node::Char(ch));
            }
        }
        "m:ctrlPr" if ctrl_ok(c) => {}
        "m:f" => {
            let (pr, a) = parts(c, "m:fPr", &["m:type"], &["m:num", "m:den"])?;
            let bar = match val(pr, "m:type").as_deref() {
                None | Some("bar") => true,
                Some("noBar") => false,
                _ => return None,
            };
            out.push(Node::Frac {
                num: row(a[0])?,
                den: row(a[1])?,
                bar,
            });
        }
        "m:sSup" | "m:sSub" | "m:sSubSup" => {
            let (pr, args): (&str, &[&str]) = match c.name.as_str() {
                "m:sSup" => ("m:sSupPr", &["m:e", "m:sup"]),
                "m:sSub" => ("m:sSubPr", &["m:e", "m:sub"]),
                _ => ("m:sSubSupPr", &["m:e", "m:sub", "m:sup"]),
            };
            let (_, a) = parts(c, pr, &[], args)?;
            let base = row(a[0])?;
            let (sub, sup) = match c.name.as_str() {
                "m:sSup" => (None, Some(row(a[1])?)),
                "m:sSub" => (Some(row(a[1])?), None),
                _ => (Some(row(a[1])?), Some(row(a[2])?)),
            };
            out.push(Node::Script { base, sub, sup });
        }
        "m:rad" => {
            let (pr, a) = parts(c, "m:radPr", &["m:degHide"], &["m:deg", "m:e"])?;
            let deg = row(a[0])?;
            let degree = if on(pr.and_then(|p| p.child("m:degHide"))) {
                if !deg.is_empty() {
                    return None;
                }
                None
            } else {
                Some(deg)
            };
            out.push(Node::Root {
                degree,
                body: row(a[1])?,
            });
        }
        "m:nary" => {
            let (pr, a) = parts(
                c,
                "m:naryPr",
                &["m:chr", "m:limLoc", "m:grow", "m:subHide", "m:supHide"],
                &["m:sub", "m:sup", "m:e"],
            )?;
            let op = match val(pr, "m:chr") {
                None => '∫',
                Some(s) => {
                    let mut cs = s.chars();
                    match (cs.next(), cs.next()) {
                        (Some(ch), None) => ch,
                        _ => return None,
                    }
                }
            };
            NARY.iter().find(|n| n.1 == op)?;
            let limit = |hide: &str, e: &Element| -> Option<Option<Row>> {
                let r = row(e)?;
                if on(pr.and_then(|p| p.child(hide))) {
                    r.is_empty().then_some(None)
                } else {
                    Some(Some(r))
                }
            };
            out.push(Node::Nary {
                op,
                sub: limit("m:subHide", a[0])?,
                sup: limit("m:supHide", a[1])?,
                body: row(a[2])?,
            });
        }
        "m:d" => {
            let (pr, a) = parts(c, "m:dPr", &["m:begChr", "m:endChr", "m:grow"], &["m:e"])?;
            let fence = |name: &str, default: char| -> Option<Option<char>> {
                match val(pr, name) {
                    None => Some(Some(default)),
                    Some(s) => {
                        let mut cs = s.chars();
                        match (cs.next(), cs.next()) {
                            (None, _) => Some(None),
                            (Some(ch), None) => Some(Some(ch)),
                            _ => None,
                        }
                    }
                }
            };
            out.push(Node::Fenced {
                open: fence("m:begChr", '(')?,
                close: fence("m:endChr", ')')?,
                body: row(a[0])?,
            });
        }
        "m:func" => {
            let (_, a) = parts(c, "m:funcPr", &[], &["m:fName", "m:e"])?;
            let (name, sub, sup) = fname(a[0])?;
            out.push(Node::Func {
                name,
                sub,
                sup,
                body: row(a[1])?,
            });
        }
        "m:acc" => {
            let (pr, a) = parts(c, "m:accPr", &["m:chr"], &["m:e"])?;
            let kind = match val(pr, "m:chr").as_deref() {
                None | Some("\u{0302}") => Accent::Hat,
                Some("\u{0304}" | "\u{0305}") => Accent::Bar,
                Some("\u{20D7}") => Accent::Vec,
                Some("\u{0307}") => Accent::Dot,
                Some("\u{0308}") => Accent::Ddot,
                Some("\u{0303}") => Accent::Tilde,
                _ => return None,
            };
            out.push(Node::Accent {
                kind,
                body: row(a[0])?,
            });
        }
        "m:bar" => {
            let (pr, a) = parts(c, "m:barPr", &["m:pos"], &["m:e"])?;
            let top = match val(pr, "m:pos").as_deref() {
                Some("top") => true,
                None | Some("bot") => false,
                _ => return None,
            };
            out.push(Node::Bar {
                top,
                body: row(a[0])?,
            });
        }
        "m:m" => {
            let mut rows = vec![];
            for k in c.elements() {
                match k.name.as_str() {
                    "m:mPr" if pr_ok(k, &["m:mcs"]) => {}
                    "m:mr" => {
                        let mut cells = vec![];
                        for e in k.elements() {
                            if !e.is("m:e") {
                                return None;
                            }
                            cells.push(row(e)?);
                        }
                        if cells.is_empty() || k.children.iter().any(stray_text) {
                            return None;
                        }
                        rows.push(cells);
                    }
                    _ => return None,
                }
            }
            if rows.is_empty() || c.children.iter().any(stray_text) {
                return None;
            }
            out.push(Node::Matrix(rows));
        }
        _ => return None,
    }
    Some(())
}

type Limits = (String, Option<Row>, Option<Row>);

fn fname(el: &Element) -> Option<Limits> {
    let kids: Vec<&Element> = el.elements().filter(|e| !e.is("m:ctrlPr")).collect();
    if el.children.iter().any(stray_text) || kids.len() != 1 {
        return None;
    }
    let name_of = |e: &Element| -> Option<String> {
        let kids: Vec<&Element> = e.elements().filter(|e| !e.is("m:ctrlPr")).collect();
        match kids.as_slice() {
            [r] if r.is("m:r") => {
                let t = run_text(r, true)?;
                FUNCS.contains(&t.as_str()).then_some(t)
            }
            _ => None,
        }
    };
    let k = kids[0];
    match k.name.as_str() {
        "m:r" => {
            let t = run_text(k, true)?;
            FUNCS.contains(&t.as_str()).then_some((t, None, None))
        }
        "m:limLow" => {
            let (_, a) = parts(k, "m:limLowPr", &[], &["m:e", "m:lim"])?;
            Some((name_of(a[0])?, Some(read_row(a[1])?), None))
        }
        "m:sSub" => {
            let (_, a) = parts(k, "m:sSubPr", &[], &["m:e", "m:sub"])?;
            Some((name_of(a[0])?, Some(read_row(a[1])?), None))
        }
        "m:sSup" => {
            let (_, a) = parts(k, "m:sSupPr", &[], &["m:e", "m:sup"])?;
            Some((name_of(a[0])?, None, Some(read_row(a[1])?)))
        }
        "m:sSubSup" => {
            let (_, a) = parts(k, "m:sSubSupPr", &[], &["m:e", "m:sub", "m:sup"])?;
            Some((name_of(a[0])?, Some(read_row(a[1])?), Some(read_row(a[2])?)))
        }
        _ => None,
    }
}

pub(crate) struct Look {
    run: Option<Element>,
    ctrl: Option<Element>,
    para: Option<Element>,
}

impl Look {
    pub(crate) fn word() -> Look {
        let fonts = Element::new("w:rFonts")
            .with_attr("w:ascii", "Cambria Math")
            .with_attr("w:hAnsi", "Cambria Math");
        let mut run = Element::new("w:rPr");
        run.children.push(XNode::El(fonts.clone()));
        let mut ctrl = run.clone();
        ctrl.children.push(XNode::El(Element::new("w:i")));
        Look {
            run: Some(run),
            ctrl: Some(ctrl),
            para: None,
        }
    }

    pub(crate) fn of(stored: &Element) -> Look {
        let mut look = Look::word();
        let runs = stored.descendants("m:r");
        if let Some(r) = runs.first() {
            look.run = r.child("w:rPr").cloned();
        }
        if let Some(c) = stored.descendants("m:ctrlPr").first() {
            look.ctrl = c.child("w:rPr").cloned();
        }
        look.para = stored.child("m:oMathParaPr").cloned();
        look
    }
}

pub(crate) fn same(stored: &Element, latex: &str) -> bool {
    let Ok(new) = tree(latex) else {
        return false;
    };
    let math = if stored.is("m:oMathPara") {
        stored.child("m:oMath")
    } else {
        Some(stored)
    };
    math.and_then(read_row).is_some_and(|old| old == new)
}

pub(crate) fn omml(latex: &str, display: bool, look: &Look) -> Result<Element, String> {
    let row = tree(latex)?;
    let mut math = Element::new("m:oMath");
    OmmlWriter { look }.row(&row, &mut math);
    if !display {
        return Ok(math);
    }
    let mut para = Element::new("m:oMathPara");
    if let Some(p) = &look.para {
        para.children.push(XNode::El(p.clone()));
    }
    para.children.push(XNode::El(math));
    Ok(para)
}

struct OmmlWriter<'a> {
    look: &'a Look,
}

fn el(name: &str) -> Element {
    Element::new(name)
}

fn push(parent: &mut Element, e: Element) {
    parent.children.push(XNode::El(e));
}

fn mval(name: &str, v: &str) -> Element {
    Element::new(name).with_attr("m:val", v)
}

impl OmmlWriter<'_> {
    fn run(&self, text: &str, upright: bool) -> Element {
        let mut r = el("m:r");
        if upright {
            let mut pr = el("m:rPr");
            push(&mut pr, mval("m:sty", "p"));
            push(&mut r, pr);
        }
        if let Some(x) = &self.look.run {
            push(&mut r, x.clone());
        }
        let mut t = el("m:t");
        t.children.push(XNode::Text(xml::escape_text(text)));
        push(&mut r, t);
        r
    }

    fn pr(&self, name: &str, mut kids: Vec<Element>) -> Element {
        let mut pr = el(name);
        let mut ctrl = el("m:ctrlPr");
        if let Some(x) = &self.look.ctrl {
            push(&mut ctrl, x.clone());
        }
        kids.push(ctrl);
        for k in kids {
            push(&mut pr, k);
        }
        pr
    }

    fn arg(&self, name: &str, row: &[Node]) -> Element {
        let mut e = el(name);
        self.row(row, &mut e);
        e
    }

    fn row(&self, row: &[Node], parent: &mut Element) {
        let mut text = String::new();
        for n in row {
            if let Node::Char(c) = n {
                text.push(*c);
                continue;
            }
            if !text.is_empty() {
                push(parent, self.run(&text, false));
                text.clear();
            }
            let e = self.node(n);
            push(parent, e);
        }
        if !text.is_empty() {
            push(parent, self.run(&text, false));
        }
    }

    fn script(&self, kind: &str, base: Element, sub: &Option<Row>, sup: &Option<Row>) -> Element {
        let mut s = el(kind);
        push(&mut s, self.pr(&format!("{kind}Pr"), vec![]));
        push(&mut s, base);
        if let Some(r) = sub {
            push(&mut s, self.arg("m:sub", r));
        }
        if let Some(r) = sup {
            push(&mut s, self.arg("m:sup", r));
        }
        s
    }

    fn scripted(&self, base: Element, sub: &Option<Row>, sup: &Option<Row>) -> Element {
        match (sub.is_some(), sup.is_some()) {
            (true, true) => self.script("m:sSubSup", base, sub, sup),
            (true, false) => self.script("m:sSub", base, sub, sup),
            (false, true) => self.script("m:sSup", base, sub, sup),
            (false, false) => base,
        }
    }

    fn node(&self, n: &Node) -> Element {
        match n {
            Node::Char(c) => self.run(&c.to_string(), false),
            Node::Frac { num, den, bar } => {
                let mut f = el("m:f");
                let kids = if *bar {
                    vec![]
                } else {
                    vec![mval("m:type", "noBar")]
                };
                push(&mut f, self.pr("m:fPr", kids));
                push(&mut f, self.arg("m:num", num));
                push(&mut f, self.arg("m:den", den));
                f
            }
            Node::Script { base, sub, sup } => self.scripted(self.arg("m:e", base), sub, sup),
            Node::Root { degree, body } => {
                let mut r = el("m:rad");
                let kids = if degree.is_none() {
                    vec![mval("m:degHide", "1")]
                } else {
                    vec![]
                };
                push(&mut r, self.pr("m:radPr", kids));
                push(&mut r, self.arg("m:deg", degree.as_deref().unwrap_or(&[])));
                push(&mut r, self.arg("m:e", body));
                r
            }
            Node::Nary { op, sub, sup, body } => {
                let mut x = el("m:nary");
                let mut kids = vec![];
                if *op != '∫' {
                    kids.push(mval("m:chr", &op.to_string()));
                }
                if sub.is_none() {
                    kids.push(mval("m:subHide", "1"));
                }
                if sup.is_none() {
                    kids.push(mval("m:supHide", "1"));
                }
                push(&mut x, self.pr("m:naryPr", kids));
                push(&mut x, self.arg("m:sub", sub.as_deref().unwrap_or(&[])));
                push(&mut x, self.arg("m:sup", sup.as_deref().unwrap_or(&[])));
                push(&mut x, self.arg("m:e", body));
                x
            }
            Node::Fenced { open, close, body } => {
                let mut d = el("m:d");
                let mut kids = vec![];
                if *open != Some('(') {
                    kids.push(mval(
                        "m:begChr",
                        &open.map(String::from).unwrap_or_default(),
                    ));
                }
                if *close != Some(')') {
                    kids.push(mval(
                        "m:endChr",
                        &close.map(String::from).unwrap_or_default(),
                    ));
                }
                push(&mut d, self.pr("m:dPr", kids));
                push(&mut d, self.arg("m:e", body));
                d
            }
            Node::Func {
                name,
                sub,
                sup,
                body,
            } => {
                let mut f = el("m:func");
                push(&mut f, self.pr("m:funcPr", vec![]));
                let mut fname = el("m:fName");
                let name_run = self.run(name, true);
                let mut e = el("m:e");
                push(&mut e, name_run.clone());
                let limit = LIMIT_FUNCS.contains(&name.as_str()) && sup.is_none();
                let head = match sub {
                    Some(s) if limit => {
                        let mut l = el("m:limLow");
                        push(&mut l, self.pr("m:limLowPr", vec![]));
                        push(&mut l, e);
                        push(&mut l, self.arg("m:lim", s));
                        l
                    }
                    _ if sub.is_none() && sup.is_none() => name_run,
                    _ => self.scripted(e, sub, sup),
                };
                push(&mut fname, head);
                push(&mut f, fname);
                push(&mut f, self.arg("m:e", body));
                f
            }
            Node::Accent { kind, body } => {
                let mut a = el("m:acc");
                let chr = match kind {
                    Accent::Hat => None,
                    Accent::Bar => Some("\u{0305}"),
                    Accent::Vec => Some("\u{20D7}"),
                    Accent::Dot => Some("\u{0307}"),
                    Accent::Ddot => Some("\u{0308}"),
                    Accent::Tilde => Some("\u{0303}"),
                };
                push(
                    &mut a,
                    self.pr(
                        "m:accPr",
                        chr.map(|c| mval("m:chr", c)).into_iter().collect(),
                    ),
                );
                push(&mut a, self.arg("m:e", body));
                a
            }
            Node::Bar { top, body } => {
                let mut b = el("m:bar");
                let kids = if *top {
                    vec![mval("m:pos", "top")]
                } else {
                    vec![]
                };
                push(&mut b, self.pr("m:barPr", kids));
                push(&mut b, self.arg("m:e", body));
                b
            }
            Node::Matrix(rows) => {
                let mut m = el("m:m");
                let width = rows.iter().map(Vec::len).max().unwrap_or(0);
                let mut mcpr = el("m:mcPr");
                push(&mut mcpr, mval("m:count", &width.to_string()));
                push(&mut mcpr, mval("m:mcJc", "center"));
                let mut mc = el("m:mc");
                push(&mut mc, mcpr);
                let mut mcs = el("m:mcs");
                push(&mut mcs, mc);
                push(&mut m, self.pr("m:mPr", vec![mcs]));
                for r in rows {
                    let mut mr = el("m:mr");
                    for c in r {
                        push(&mut mr, self.arg("m:e", c));
                    }
                    push(&mut m, mr);
                }
                m
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hanji_package::xml::fragment;

    fn ns(x: &str) -> String {
        x.replacen(
            ">",
            &format!(" xmlns:m=\"{MATH_NS}\" xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">"),
            1,
        )
    }

    fn round(latex: &str) -> (String, Element) {
        let e = omml(latex, false, &Look::word()).unwrap();
        let back = latex_of(&fragment(&ns(&e.to_xml())))
            .unwrap_or_else(|| panic!("{latex} did not read back from {}", e.to_xml()));
        (back, e)
    }

    fn stable(latex: &str) -> String {
        let (once, e1) = round(latex);
        let (twice, e2) = round(&once);
        assert_eq!(once, twice, "{latex}: canonical form moved");
        assert_eq!(e1.to_xml(), e2.to_xml(), "{latex}: OMML moved");
        once
    }

    #[test]
    fn every_subset_construct_reads_back_in_canonical_form() {
        let cases = [
            ("\\frac{a+b}{c}", "\\frac{a+b}{c}"),
            ("\\binom{n}{k}", "\\binom{n}{k}"),
            ("x^2", "x^2"),
            ("x^{n-k}", "x^{n-k}"),
            ("x_i", "x_i"),
            ("a_{ij}", "a_{ij}"),
            ("x_i^2", "x_i^2"),
            ("x^2_i", "x_i^2"),
            ("\\sqrt{x}", "\\sqrt{x}"),
            ("\\sqrt[3]{x}", "\\sqrt[3]{x}"),
            ("\\sum_{i=1}^{n} x_i", "\\sum_{i=1}^{n}x_i"),
            ("\\prod_{k=1}^{n} k", "\\prod_{k=1}^{n}k"),
            ("\\int_{0}^{1} f(x)\\,dx", "\\int_{0}^{1}f(x)dx"),
            ("\\iint", "\\iint"),
            ("\\oint_C", "\\oint_{C}"),
            ("(x)", "(x)"),
            ("[x]", "[x]"),
            ("\\{x\\}", "\\{x\\}"),
            ("|x|", "|x|"),
            ("\\langle x\\rangle", "\\langle x\\rangle"),
            ("\\left(\\frac{a}{b}\\right)", "\\left(\\frac{a}{b}\\right)"),
            ("\\left(x\\right)", "(x)"),
            ("\\left.x\\right|", "\\left.x\\right|"),
            (
                "\\sum_{k=1}^{n}k^3=\\left(\\frac{n(n+1)}{2}\\right)^2",
                "\\sum_{k=1}^{n}k^3=\\left(\\frac{n(n+1)}{2}\\right)^2",
            ),
            ("\\left[0,1\\right)", "\\left[0,1\\right)"),
            ("\\alpha+\\beta\\le\\infty", "\\alpha+\\beta\\le\\infty"),
            ("a\\pm b\\to c", "a\\pm b\\to c"),
            ("\\sin x", "\\sin x"),
            ("\\cos^2\\theta", "\\cos^2\\theta"),
            ("\\ln x", "\\ln x"),
            ("\\det A", "\\det A"),
            ("\\lim_{n\\to\\infty} a_n", "\\lim_{n\\to\\infty} a_n"),
            ("\\log_2 x", "\\log_2 x"),
            ("\\hat{x}", "\\hat{x}"),
            ("\\bar{x}", "\\bar{x}"),
            ("\\vec{v}", "\\vec{v}"),
            ("\\dot{x}", "\\dot{x}"),
            ("\\ddot{x}", "\\ddot{x}"),
            ("\\tilde{x}", "\\tilde{x}"),
            ("\\overline{x}", "\\overline{x}"),
            ("\\underline{x}", "\\underline{x}"),
            (
                "\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}",
                "\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}",
            ),
            (
                "\\begin{bmatrix}1&0\\\\0&1\\end{bmatrix}",
                "\\begin{bmatrix}1&0\\\\0&1\\end{bmatrix}",
            ),
            (
                "\\begin{vmatrix}a&b\\\\c&d\\end{vmatrix}",
                "\\begin{vmatrix}a&b\\\\c&d\\end{vmatrix}",
            ),
            (
                "\\begin{matrix}a\\\\b\\end{matrix}",
                "\\begin{matrix}a\\\\b\\end{matrix}",
            ),
            (
                "x=\\frac{-b\\pm\\sqrt{b^2-4ac}}{2a}",
                "x=\\frac{-b\\pm\\sqrt{b^2-4ac}}{2a}",
            ),
            (
                "\\sin^2\\theta+\\cos^2\\theta=1",
                "\\sin^2\\theta+\\cos^2\\theta=1",
            ),
            (
                "\\lim_{x\\to0}\\frac{\\sin x}{x}=1",
                "\\lim_{x\\to0}\\frac{\\sin x}{x}=1",
            ),
            ("f'(x)", "f'(x)"),
            ("\\sin{x+y}", "\\sin{x+y}"),
            ("\\sum{a}b", "\\sum{a}b"),
            ("{x^2}^3", "{x^2}^3"),
            ("{}^2", "{}^2"),
            ("\\max", "\\max"),
            ("\\max_{x}f", "\\max_x f"),
        ];
        for (input, canonical) in cases {
            assert_eq!(stable(input), canonical, "{input}");
        }
    }

    #[test]
    fn word_writes_each_structure_as_the_probes_recorded() {
        let x = |l: &str| omml(l, false, &Look::word()).unwrap().to_xml();
        let sum = x("\\sum_{i=1}^{n} x_i");
        assert!(sum.contains("<m:chr m:val=\"∑\"/>"), "{sum}");
        assert!(!sum.contains("limLoc"), "{sum}");
        let int = x("\\int_0^1 x");
        assert!(!int.contains("m:chr"), "{int}");
        let root = x("\\sqrt{x}");
        assert!(
            root.contains("<m:degHide m:val=\"1\"/>") && root.contains("<m:deg/>"),
            "{root}"
        );
        let paren = x("(x)");
        assert!(
            !paren.contains("begChr") && !paren.contains("endChr"),
            "{paren}"
        );
        let brack = x("[x]");
        assert!(
            brack.contains("<m:begChr m:val=\"[\"/><m:endChr m:val=\"]\"/>"),
            "{brack}"
        );
        let sin = x("\\sin x");
        assert!(
            sin.contains("<m:fName><m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr>"),
            "{sin}"
        );
        let lim = x("\\lim_{n\\to\\infty} a_n");
        assert!(lim.contains("<m:fName><m:limLow>"), "{lim}");
        let log = x("\\log_2 x");
        assert!(log.contains("<m:fName><m:sSub>"), "{log}");
        let hat = x("\\hat{x}");
        assert!(!hat.contains("m:chr"), "{hat}");
        let vec = x("\\vec{v}");
        assert!(vec.contains("<m:chr m:val=\"\u{20D7}\"/>"), "{vec}");
        let over = x("\\overline{x}");
        assert!(over.contains("<m:pos m:val=\"top\"/>"), "{over}");
        let m = x("\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}");
        assert!(
            m.starts_with("<m:oMath><m:d>")
                && m.contains(
                    "<m:mcs><m:mc><m:mcPr><m:count m:val=\"2\"/><m:mcJc m:val=\"center\"/>"
                ),
            "{m}"
        );
        let minus = x("a-b");
        assert!(minus.contains("<m:t>a-b</m:t>"), "{minus}");
        assert!(minus.contains(
            "<w:rPr><w:rFonts w:ascii=\"Cambria Math\" w:hAnsi=\"Cambria Math\"/></w:rPr>"
        ));
        let frac = x("\\frac{a}{b}");
        assert!(frac.contains(
            "<m:ctrlPr><w:rPr><w:rFonts w:ascii=\"Cambria Math\" w:hAnsi=\"Cambria Math\"/><w:i/></w:rPr></m:ctrlPr>"
        ), "{frac}");
        let display = omml("x", true, &Look::word()).unwrap().to_xml();
        assert!(display.starts_with("<m:oMathPara><m:oMath>"), "{display}");
        assert!(!display.contains("oMathParaPr"), "{display}");
    }

    #[test]
    fn the_corpus_equations_read_as_latex() {
        let ls = r#"<m:oMathPara><m:oMath><m:sSup><m:sSupPr><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:sSupPr><m:e><m:d><m:dPr><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:dPr><m:e><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr><m:t>x+a</m:t></m:r></m:e></m:d></m:e><m:sup><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr><m:t>n</m:t></m:r></m:sup></m:sSup><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>=</m:t></m:r><m:nary><m:naryPr><m:chr m:val="∑"/><m:grow m:val="1"/><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:naryPr><m:sub><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>k=0</m:t></m:r></m:sub><m:sup><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>n</m:t></m:r></m:sup><m:e><m:d><m:dPr><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:dPr><m:e><m:f><m:fPr><m:type m:val="noBar"/><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:fPr><m:num><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>n</m:t></m:r></m:num><m:den><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>k</m:t></m:r></m:den></m:f></m:e></m:d><m:sSup><m:sSupPr><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:sSupPr><m:e><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>x</m:t></m:r></m:e><m:sup><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>k</m:t></m:r></m:sup></m:sSup><m:sSup><m:sSupPr><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr></m:ctrlPr></m:sSupPr><m:e><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>a</m:t></m:r></m:e><m:sup><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:eastAsia="Cambria Math" w:hAnsi="Cambria Math" w:cs="Cambria Math"/></w:rPr><m:t>n-k</m:t></m:r></m:sup></m:sSup></m:e></m:nary></m:oMath></m:oMathPara>"#;
        let e = fragment(&ns(ls));
        let latex = latex_of(&e).unwrap();
        assert_eq!(latex, "(x+a)^n=\\sum_{k=0}^{n}\\binom{n}{k}x^ka^{n-k}");
        assert!(same(&e, &latex));
        assert!(same(
            &e,
            "(x+a)^n = \\sum_{k=0}^{n} \\binom{n}{k} x^k a^{n-k}"
        ));
        let rewritten = omml(&latex, true, &Look::of(&e)).unwrap();
        assert_eq!(latex_of(&rewritten).as_deref(), Some(latex.as_str()));

        let tw = r#"<m:oMathPara><m:oMath><m:f><m:fPr><m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/><w:i/></w:rPr></m:ctrlPr></m:fPr><m:num><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr><m:t>3</m:t></m:r></m:num><m:den><m:r><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr><m:t>4</m:t></m:r></m:den></m:f></m:oMath></m:oMathPara>"#;
        let e = fragment(&ns(tw));
        assert_eq!(latex_of(&e).as_deref(), Some("\\frac{3}{4}"));
        let edited = omml("\\frac{3}{5}", true, &Look::of(&e)).unwrap().to_xml();
        assert!(edited.contains("<m:ctrlPr><w:rPr><w:rFonts w:ascii=\"Cambria Math\" w:hAnsi=\"Cambria Math\"/><w:i/></w:rPr></m:ctrlPr>"), "{edited}");
    }

    #[test]
    fn omml_outside_the_subset_has_no_latex() {
        let outside = [
            "<m:oMath><m:eqArr><m:e><m:r><m:t>a</m:t></m:r></m:e></m:eqArr></m:oMath>",
            "<m:oMath><m:groupChr><m:e><m:r><m:t>a</m:t></m:r></m:e></m:groupChr></m:oMath>",
            "<m:oMath><m:borderBox><m:e><m:r><m:t>a</m:t></m:r></m:e></m:borderBox></m:oMath>",
            "<m:oMath><m:r><m:rPr><m:nor/></m:rPr><m:t>if</m:t></m:r></m:oMath>",
            "<m:oMath><m:r><w:rPr><w:color w:val=\"FF0000\"/></w:rPr><m:t>a</m:t></m:r></m:oMath>",
            "<m:oMath><m:r><w:rPr><w:b/></w:rPr><m:t>a</m:t></m:r></m:oMath>",
            "<m:oMath><m:r><m:t>a b</m:t></m:r></m:oMath>",
            "<m:oMath><m:r><m:t>(a</m:t></m:r></m:oMath>",
            "<m:oMath><m:f><m:fPr><m:type m:val=\"noBar\"/></m:fPr><m:num/><m:den/></m:f></m:oMath>",
            "<m:oMath><m:f><m:fPr><m:type m:val=\"lin\"/></m:fPr><m:num/><m:den/></m:f></m:oMath>",
            "<m:oMath></m:oMath>",
            "<m:oMathPara><m:oMath><m:r><m:t>a</m:t></m:r></m:oMath><m:oMath><m:r><m:t>b</m:t></m:r></m:oMath></m:oMathPara>",
            "<m:oMath><m:func><m:fName><m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr><m:t>erf</m:t></m:r></m:fName><m:e/></m:func></m:oMath>",
            "<m:oMath><m:r><m:t>∑</m:t></m:r></m:oMath>",
        ];
        for x in outside {
            assert!(latex_of(&fragment(&ns(x))).is_none(), "{x}");
        }
    }

    #[test]
    fn refusals_name_what_is_wrong() {
        let refused = [
            ("\\color{red}{x}", "\\color"),
            ("\\begin{cases}a\\end{cases}", "cases"),
            ("\\tag{1}", "\\tag"),
            ("\\text{if}", "\\text"),
            ("a$b", "\"$\""),
            ("\\frac{a}{b", "not closed"),
            ("x}", "closes no"),
            ("(a", "not closed"),
            ("a)", "closes no bracket"),
            ("√x", "not LaTeX"),
            ("\\foo", "\\foo"),
            ("a\\\\b", "one line"),
            ("x^^2", "needs its argument"),
            ("x^2^3", "double superscript"),
            ("\\,", "empty"),
            ("\\left(x", "without its \\right"),
            ("\\operatorname{erf}x", "erf"),
        ];
        for (latex, needle) in refused {
            let err = check(latex).expect_err(latex);
            assert!(err.contains(needle), "{latex}: {err}");
        }
    }

    #[test]
    fn edited_spacing_is_the_same_equation() {
        let e = omml("\\int_{0}^{T}ma(t)^2dt", false, &Look::word()).unwrap();
        assert!(same(&e, "\\int_{0}^{T}m\\,a(t)^2\\,dt"));
        assert!(!same(&e, "\\int_{0}^{T}ma(t)^3dt"));
    }
}
