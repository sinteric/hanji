import re
import unicodedata


class MathError(Exception):
    def __init__(self, flag, col, msg):
        super().__init__(msg)
        self.flag = flag
        self.col = col
        self.msg = msg


FUNCS = ('sin', 'cos', 'tan', 'cot', 'sec', 'csc', 'arcsin', 'arccos', 'arctan', 'sinh', 'cosh', 'tanh', 'log',
         'ln', 'lg', 'exp', 'lim', 'max', 'min', 'det', 'sup', 'inf', 'arg', 'deg', 'dim', 'gcd', 'Pr')

NARY = {'sum': '∑', 'prod': '∏', 'coprod': '∐', 'int': '∫', 'iint': '∬', 'iiint': '∭', 'oint': '∮',
        'bigcup': '⋃', 'bigcap': '⋂'}
NARY_CHARS = set(NARY.values())

ACCENT_CMDS = {'hat': 'hat', 'widehat': 'hat', 'bar': 'bar', 'overline': 'bar', 'vec': 'vec',
               'overrightarrow': 'vec', 'dot': 'dot', 'ddot': 'ddot', 'tilde': 'tilde', 'widetilde': 'tilde'}
ACCENT_MARKS = {'\u0302': 'hat', '\u0304': 'bar', '\u0305': 'bar', '\u20d7': 'vec', '\u0307': 'dot',
                '\u0308': 'ddot', '\u0303': 'tilde'}

GREEK = {
    'alpha': 'α', 'beta': 'β', 'gamma': 'γ', 'delta': 'δ', 'epsilon': 'ε', 'varepsilon': 'ε', 'zeta': 'ζ',
    'eta': 'η', 'theta': 'θ', 'vartheta': 'θ', 'iota': 'ι', 'kappa': 'κ', 'lambda': 'λ', 'mu': 'μ', 'nu': 'ν',
    'xi': 'ξ', 'pi': 'π', 'varpi': 'π', 'rho': 'ρ', 'varrho': 'ρ', 'sigma': 'σ', 'varsigma': 'ς', 'tau': 'τ',
    'upsilon': 'υ', 'phi': 'φ', 'varphi': 'φ', 'chi': 'χ', 'psi': 'ψ', 'omega': 'ω', 'Gamma': 'Γ',
    'Delta': 'Δ', 'Theta': 'Θ', 'Lambda': 'Λ', 'Xi': 'Ξ', 'Pi': 'Π', 'Sigma': 'Σ', 'Upsilon': 'Υ', 'Phi': 'Φ',
    'Psi': 'Ψ', 'Omega': 'Ω',
}

SYMBOLS = {
    'pm': '±', 'mp': '∓', 'times': '×', 'cdot': '⋅', 'div': '÷', 'ast': '∗', 'le': '≤', 'leq': '≤', 'ge': '≥',
    'geq': '≥', 'ne': '≠', 'neq': '≠', 'approx': '≈', 'equiv': '≡', 'sim': '∼', 'simeq': '≃', 'cong': '≅',
    'propto': '∝', 'infty': '∞', 'partial': '∂', 'nabla': '∇', 'to': '→', 'rightarrow': '→', 'leftarrow': '←',
    'gets': '←', 'leftrightarrow': '↔', 'Rightarrow': '⇒', 'Leftarrow': '⇐', 'Leftrightarrow': '⇔',
    'implies': '⇒', 'iff': '⇔', 'mapsto': '↦', 'in': '∈', 'notin': '∉', 'ni': '∋', 'subset': '⊂',
    'supset': '⊃', 'subseteq': '⊆', 'supseteq': '⊇', 'cup': '∪', 'cap': '∩', 'emptyset': '∅',
    'varnothing': '∅', 'forall': '∀', 'exists': '∃', 'neg': '¬', 'land': '∧', 'lor': '∨', 'wedge': '∧',
    'vee': '∨', 'cdots': '⋯', 'ldots': '…', 'dots': '…', 'vdots': '⋮', 'ddots': '⋱', 'circ': '∘', 'prime': '′',
    'ell': 'ℓ', 'hbar': 'ℏ', 'angle': '∠', 'perp': '⊥', 'parallel': '∥', 'degree': '°', 'll': '≪', 'gg': '≫',
    'lt': '<', 'gt': '>', 'mid': '∣', 'star': '⋆', 'bullet': '∙', 'therefore': '∴', 'because': '∵',
    'percent': '%', '%': '%', '#': '#', '&': '&', '_': '_', ',': ' ', ';': ' ', ':': ' ', '!': '', ' ': ' ',
    'quad': ' ', 'qquad': ' ', 'colon': ':',
}
SPACE_CMDS = {',', ';', ':', '!', ' ', 'quad', 'qquad'}
IGNORED_CMDS = {'limits', 'nolimits', 'displaystyle', 'textstyle', 'big', 'Big', 'bigg', 'Bigg', 'bigl', 'bigr',
                'Bigl', 'Bigr', 'biggl', 'biggr', 'Biggl', 'Biggr', 'middle'}
TEXT_CMDS = {'text', 'mathrm', 'textrm', 'mathit', 'mathbf', 'boldsymbol', 'textbf', 'textit', 'operatorname'}
OUTSIDE_CMDS = {'tag', 'color', 'textcolor', 'colorbox', 'overbrace', 'underbrace', 'boxed', 'stackrel',
                'overset', 'underset', 'substack', 'mathbb', 'mathcal', 'mathfrak', 'mathscr', 'cancel',
                'label', 'notag', 'nonumber', 'xrightarrow', 'phantom', 'hline', 'cline', 'hspace', 'vspace',
                'newline', 'cases', 'choose', 'over', 'atop', 'not'}
MATRIX_ENVS = {'matrix': None, 'pmatrix': ('(', ')'), 'bmatrix': ('[', ']'), 'Bmatrix': ('{', '}'),
               'vmatrix': ('|', '|'), 'Vmatrix': ('‖', '‖')}
LATEX_DELIMS = {'(': ')', '[': ']', '\\{': '\\}', '\\langle': '\\rangle', '\\lfloor': '\\rfloor',
                '\\lceil': '\\rceil'}
DELIM_CHAR = {'(': '(', ')': ')', '[': '[', ']': ']', '\\{': '{', '\\}': '}', '\\langle': '⟨', '\\rangle': '⟩',
              '\\lfloor': '⌊', '\\rfloor': '⌋', '\\lceil': '⌈', '\\rceil': '⌉', '|': '|', '\\|': '‖',
              '\\vert': '|', '\\Vert': '‖', '\\lvert': '|', '\\rvert': '|', '\\lVert': '‖', '\\rVert': '‖',
              '.': '', '{': '{', '}': '}', '⟨': '⟨', '⟩': '⟩', '‖': '‖'}

UM_STRUCT = set('√∛∜▒■¦〖〗┬┴▁¯\u2061') | NARY_CHARS | set(ACCENT_MARKS)
UM_OUTSIDE = set('#█┤├□▭⏞⏟')
LATEX_IN_UM = re.compile(r'\\[A-Za-z]+|\\[{}$,;!]')

OPEN_CLOSE = {'(': ')', '[': ']', '{': '}', '⟨': '⟩', '⌊': '⌋', '⌈': '⌉'}
CLOSERS = set(OPEN_CLOSE.values())

UM_OPERATORS = set('+-−±∓×⋅·∙÷=≠<>≤≥≈≡∼≃≅∝→←↔⇒⇐⇔↦∈∉∋⊂⊃⊆⊇∪∩∧∨,;:∣∗∘') | {'&', '@', '▒'}

CHAR_NORMAL = {'−': '-', '·': '⋅', '∙': '⋅', '⋯': '…', "'": '′', 'ϵ': 'ε', 'ϕ': 'φ', 'ϑ': 'θ', '∣': '|',
               '∗': '*', 'ℎ': 'h'}


def norm_char(c):
    if '\U0001d400' <= c <= '\U0001d7ff':
        c = unicodedata.normalize('NFKC', c)
    return CHAR_NORMAL.get(c, c)


def C(ch):
    return ('c', ch)


SP = ('sp',)


def latex_tokens(s):
    toks = []
    i = 0
    while i < len(s):
        ch = s[i]
        if ch == '\\':
            m = re.match(r'\\([A-Za-z]+)', s[i:])
            if m:
                toks.append(('cmd', m.group(1), i))
                i += len(m.group(0))
                continue
            if i + 1 < len(s):
                toks.append(('cmd', s[i + 1], i))
                i += 2
                continue
            raise MathError('bad_math', i, 'a lone \\ at the end of the equation.')
        if ch.isspace():
            toks.append(('ws', ' ', i))
        else:
            toks.append(('ch', ch, i))
        i += 1
    return toks


class Latex:
    def __init__(self, s):
        self.s = s
        self.t = latex_tokens(s)
        self.i = 0

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else None

    def col(self):
        p = self.peek()
        return p[2] if p else len(self.s)

    def skip_ws(self):
        while self.peek() and self.peek()[0] == 'ws':
            self.i += 1

    def parse(self):
        row = self.row(())
        if self.peek() is not None:
            tok = self.peek()
            raise MathError('unbalanced', tok[2], '"%s" closes nothing.' % self.show(tok))
        return row

    def show(self, tok):
        return '\\' + tok[1] if tok[0] == 'cmd' else tok[1]

    def at_stop(self, stops):
        tok = self.peek()
        if tok is None:
            return True
        key = ('\\' + tok[1]) if tok[0] == 'cmd' else tok[1]
        return key in stops

    def row(self, stops):
        out = []
        while not self.at_stop(stops):
            tok = self.peek()
            kind, val, pos = tok
            if kind == 'ch' and val in '^_':
                self.i += 1
                self.script(out, val, pos)
                continue
            if kind == 'ch' and val == '}':
                raise MathError('unbalanced', pos, '"}" closes no "{".')
            if kind == 'ch' and val in ')]':
                raise MathError('unbalanced', pos, '"%s" closes nothing: brackets come in pairs.' % val)
            if kind == 'ch' and val == '&':
                raise MathError('bad_math', pos, '"&" separates the cells of a matrix only.')
            if kind == 'cmd' and val == '\\':
                raise MathError('outside_subset', pos, '"\\\\" separates the rows of a matrix only; an equation '
                                                       'has one line.')
            if kind == 'cmd' and val in ('right', '}', 'rangle', 'rfloor', 'rceil'):
                raise MathError('unbalanced', pos, '"\\%s" closes nothing.' % val)
            if kind == 'cmd' and val == 'end':
                raise MathError('unbalanced', pos, '"\\end" without its "\\begin".')
            out.append(self.atom())
        return out

    def script(self, out, which, pos):
        self.skip_ws()
        if self.peek() is None or self.at_stop(('}', '&', '\\\\', '\\right', '\\end', ')', ']')):
            raise MathError('bad_math', pos, '"%s" has nothing after it.' % which)
        tok = self.peek()
        if tok[0] == 'ch' and tok[1] in '^_':
            raise MathError('bad_math', pos, '"%s%s": a script needs its argument.' % (which, tok[1]))
        arg = self.arg()
        key = 'sup' if which == '^' else 'sub'
        base = out.pop() if out else ('grp', [])
        while base == SP and out:
            base = out.pop()
        if base[0] == 'nary':
            lims = dict(base[1])
            if key in lims:
                raise MathError('bad_math', pos, 'the operator already has a %s limit.' % ('upper' if key == 'sup'
                                                                                         else 'lower'))
            lims[key] = arg
            out.append(('nary', tuple(sorted(lims.items()))))
            return
        if base[0] in ('sup', 'sub', 'subsup'):
            have = {'sup': base[0] in ('sup', 'subsup'), 'sub': base[0] in ('sub', 'subsup')}
            if have[key]:
                raise MathError('bad_math', pos, 'double %s: put braces around the base first.' %
                                ('superscript' if key == 'sup' else 'subscript'))
            if base[0] == 'sup':
                out.append(('subsup', base[1], arg, base[2]))
            else:
                out.append(('subsup', base[1], base[2], arg))
            return
        out.append((key, base, arg))

    def arg(self):
        self.skip_ws()
        tok = self.peek()
        if tok is None:
            raise MathError('bad_math', len(self.s), 'a command is missing its argument at the end.')
        kind, val, pos = tok
        if kind == 'ch' and val == '{':
            self.i += 1
            r = self.row(('}',))
            self.close('}', pos)
            return r
        if kind == 'ch' and val in '}&^_':
            raise MathError('bad_math', pos, 'an argument is missing before "%s".' % val)
        if kind == 'cmd' and val in ('right', 'end', '\\'):
            raise MathError('bad_math', pos, 'an argument is missing before "\\%s".' % val)
        return [self.atom()]

    def close(self, ch, opened_at):
        tok = self.peek()
        if tok is None or tok[1] != ch:
            raise MathError('unbalanced', opened_at, '"%s" is not closed.' % {'}': '{', ']': '[', ')': '('}[ch])
        self.i += 1

    def find_close(self, opener, closer):
        depth = 0
        brace = 0
        for k in range(self.i + 1, len(self.t)):
            kind, val, _ = self.t[k]
            key = ('\\' + val) if kind == 'cmd' else val
            if key == '{':
                brace += 1
            elif key == '}':
                if brace == 0:
                    return None
                brace -= 1
            elif brace == 0:
                if key in ('&', '\\\\', '\\right', '\\end'):
                    return None
                if key == opener and opener != closer:
                    depth += 1
                elif key == closer:
                    if depth == 0:
                        return k
                    depth -= 1
        return None

    def delimited(self, opener, closer):
        pos = self.peek()[2]
        end = self.find_close(opener, closer)
        if end is None:
            if opener == '|':
                self.i += 1
                return C('|')
            if opener == '\\|':
                self.i += 1
                return C('‖')
            raise MathError('unbalanced', pos, '"%s" is not closed: brackets come in pairs.' % opener)
        self.i += 1
        inner = self.row((closer,))
        self.i += 1
        return ('d', DELIM_CHAR[opener], DELIM_CHAR[closer], inner)

    def delim_token(self, what):
        self.skip_ws()
        tok = self.peek()
        if tok is None:
            raise MathError('bad_math', len(self.s), '\\%s needs a bracket after it.' % what)
        key = ('\\' + tok[1]) if tok[0] == 'cmd' else tok[1]
        if key not in DELIM_CHAR:
            raise MathError('bad_math', tok[2], '\\%s needs a bracket after it, not "%s".' % (what, key))
        self.i += 1
        return DELIM_CHAR[key]

    def atom(self):
        kind, val, pos = self.peek()
        if kind == 'ws':
            self.i += 1
            return SP
        if kind == 'ch':
            if val == '{':
                self.i += 1
                r = self.row(('}',))
                self.close('}', pos)
                return ('grp', r)
            if val in ('(', '['):
                return self.delimited(val, OPEN_CLOSE[val])
            if val == '|':
                return self.delimited('|', '|')
            if val == '$':
                raise MathError('dollar_in_math', pos, 'an equation cannot hold "$": write money as text outside '
                                                       'the equation.')
            if val in UM_STRUCT:
                raise MathError('wrong_syntax', pos, '"%s" is not LaTeX: write fractions, roots, sums and accents '
                                                     'as commands (\\frac, \\sqrt, \\sum, \\hat …).' % val)
            if val in '#%':
                raise MathError('bad_math', pos, '"%s" is written \\%s.' % (val, val))
            if val == '~':
                self.i += 1
                return SP
            self.i += 1
            return C(norm_char(val))
        self.i += 1
        if val in ('frac', 'dfrac', 'tfrac', 'binom', 'dbinom', 'tbinom'):
            num = self.arg()
            den = self.arg()
            if 'binom' in val:
                return ('d', '(', ')', [('frac', num, den, False)])
            return ('frac', num, den, True)
        if val == 'sqrt':
            self.skip_ws()
            deg = None
            tok = self.peek()
            if tok and tok[0] == 'ch' and tok[1] == '[':
                self.i += 1
                deg = self.row((']',))
                self.close(']', tok[2])
            return ('rad', deg, self.arg())
        if val in NARY:
            return ('nary', (('chr', NARY[val]),))
        if val in FUNCS:
            return ('fn', val)
        if val in ACCENT_CMDS:
            return ('acc', ACCENT_CMDS[val], self.arg())
        if val == 'underline':
            return ('under', self.arg())
        if val in GREEK:
            return C(GREEK[val])
        if val == '$':
            raise MathError('dollar_in_math', pos, 'an equation cannot hold "$": write money as text outside the '
                                                   'equation.')
        if val in SPACE_CMDS:
            return SP
        if val in IGNORED_CMDS:
            return SP
        if val in SYMBOLS:
            return C(SYMBOLS[val])
        if val in TEXT_CMDS:
            self.skip_ws()
            tok = self.peek()
            if not tok or tok[1] != '{':
                raise MathError('bad_math', pos, '\\%s{…} takes its text in braces.' % val)
            k = self.i + 1
            depth = 0
            chars = []
            while k < len(self.t):
                tk = self.t[k]
                if tk[1] == '{' and tk[0] == 'ch':
                    depth += 1
                elif tk[1] == '}' and tk[0] == 'ch':
                    if depth == 0:
                        break
                    depth -= 1
                chars.append(tk[1] if tk[0] != 'ws' else ' ')
                k += 1
            if k >= len(self.t):
                raise MathError('unbalanced', pos, '\\%s{ is not closed.' % val)
            self.i = k + 1
            text = ''.join(chars)
            if val == 'operatorname' and text.strip() in FUNCS:
                return ('fn', text.strip())
            return ('grp', [SP if c == ' ' else C(norm_char(c)) for c in text])
        if val == 'left':
            beg = self.delim_token('left')
            inner = self.row(('\\right',))
            if self.peek() is None:
                raise MathError('unbalanced', pos, '\\left without its \\right.')
            self.i += 1
            end = self.delim_token('right')
            return ('d', beg, end, inner)
        if val == 'begin':
            return self.env(pos)
        if ('\\' + val) in LATEX_DELIMS:
            self.i -= 1
            return self.delimited('\\' + val, LATEX_DELIMS['\\' + val])
        if val in ('|', 'Vert', 'vert'):
            self.i -= 1
            return self.delimited('\\' + val, '\\' + val)
        if val in OUTSIDE_CMDS:
            raise MathError('outside_subset', pos, '\\%s is not in what an equation can hold here.' % val)
        raise MathError('unknown_command', pos, '\\%s is not a command of this notation.' % val)

    def env(self, pos):
        tok = self.peek()
        if not tok or tok[1] != '{':
            raise MathError('bad_math', pos, '\\begin{…} names its environment in braces.')
        name, k = self.env_name()
        if name not in MATRIX_ENVS:
            raise MathError('outside_subset', pos, '\\begin{%s} is not in what an equation can hold here (matrices '
                                                   'only: %s).' % (name, ', '.join(MATRIX_ENVS)))
        self.i = k
        rows = []
        cells = []
        while True:
            cell = self.row(('&', '\\\\', '\\end'))
            cells.append(cell)
            tok = self.peek()
            if tok is None:
                raise MathError('unbalanced', pos, '\\begin{%s} without its \\end{%s}.' % (name, name))
            self.i += 1
            if tok[1] == '&':
                continue
            rows.append(cells)
            cells = []
            if tok[1] == '\\':
                self.skip_ws()
                nt = self.peek()
                if nt and nt[0] == 'cmd' and nt[1] == 'end':
                    self.i += 1
                    break
                continue
            break
        end, k = self.env_name()
        if end != name:
            raise MathError('unbalanced', pos, '\\begin{%s} is closed by \\end{%s}.' % (name, end))
        self.i = k
        while rows and all(not [x for x in c if x != SP] for c in rows[-1]):
            rows.pop()
        node = ('m', rows)
        d = MATRIX_ENVS[name]
        return ('d', d[0], d[1], [node]) if d else node

    def env_name(self):
        tok = self.peek()
        if not tok or tok[1] != '{':
            raise MathError('bad_math', self.col(), 'an environment name in braces is missing.')
        k = self.i + 1
        name = ''
        while k < len(self.t) and self.t[k][1] != '}':
            name += self.t[k][1]
            k += 1
        if k >= len(self.t):
            raise MathError('unbalanced', tok[2], 'the environment name is not closed by "}".')
        return name.strip(), k + 1


def um_prepare(s):
    out = []
    for ch in s:
        if '\U0001d400' <= ch <= '\U0001d7ff':
            out.append(unicodedata.normalize('NFKC', ch))
            continue
        d = unicodedata.normalize('NFD', ch)
        if len(d) > 1 and 'LATIN' in unicodedata.name(ch, '') and all(c in ACCENT_MARKS for c in d[1:]):
            out.append(d)
            continue
        out.append(ch)
    return ''.join(out)


def is_alnum(ch):
    return ch.isalnum() and ch not in UM_STRUCT and ch not in UM_OUTSIDE


class UnicodeMath:
    def __init__(self, s):
        self.s = um_prepare(s)
        self.i = 0

    def peek(self, k=0):
        j = self.i + k
        return self.s[j] if j < len(self.s) else None

    def parse(self):
        m = LATEX_IN_UM.search(self.s)
        if m:
            raise MathError('wrong_syntax', m.start(), '"%s" is LaTeX: write the character or the structure itself '
                                                       '(α, ≤, a/b, √x, ∑_(i=1)^n).' % m.group(0))
        for k, ch in enumerate(self.s):
            if ch == '$':
                raise MathError('dollar_in_math', k, 'an equation cannot hold "$": write money as text outside the '
                                                     'equation.')
            if ch in UM_OUTSIDE:
                raise MathError('outside_subset', k, '"%s" is not in what an equation can hold here.' % ch)
        r = self.row(())
        if self.i < len(self.s):
            raise MathError('unbalanced', self.i, '"%s" closes nothing.' % self.s[self.i])
        return r

    def row(self, stops):
        items = []
        while self.i < len(self.s) and self.s[self.i] not in stops:
            ch = self.s[self.i]
            pos = self.i
            if ch in CLOSERS or ch == '〗':
                raise MathError('unbalanced', pos, '"%s" closes nothing: brackets come in pairs.' % ch)
            if ch in '^_┬':
                self.i += 1
                self.script(items, 'sup' if ch == '^' else 'sub', pos)
                continue
            if ch in '/¦':
                self.i += 1
                items.append(('slash', ch == '/', pos))
                continue
            if ch in ACCENT_MARKS:
                self.i += 1
                if not items or items[-1][0] in ('op', 'sp', 'slash'):
                    raise MathError('bad_math', pos, 'an accent follows the letter it is on.')
                base = items.pop()
                items.append(('acc', ACCENT_MARKS[ch], [self.finish(base)]))
                continue
            items.append(self.primary())
        return self.build(items)

    def script(self, items, key, pos):
        if self.i >= len(self.s) or self.s[self.i] in ' ^_/' or self.s[self.i] in CLOSERS:
            raise MathError('bad_math', pos, 'a script needs its argument right after "%s".' % self.s[pos])
        arg = self.operand()
        k = len(items) - 1
        if k < 0 or items[k][0] in ('op', 'sp', 'slash'):
            base = ('grp', [])
        else:
            base = items.pop()
        if base[0] == 'nary':
            lims = dict(base[1])
            if key in lims:
                raise MathError('bad_math', pos, 'the operator already has this limit.')
            lims[key] = arg
            items.append(('nary', tuple(sorted(lims.items()))))
            return
        if base[0] in ('sup', 'sub', 'subsup'):
            have = base[0] == 'subsup' or base[0] == key
            if have:
                raise MathError('bad_math', pos, 'a double script: put the base in parentheses first.')
            if base[0] == 'sup':
                items.append(('subsup', base[1], arg, base[2]))
            else:
                items.append(('subsup', base[1], base[2], arg))
            return
        items.append((key, self.finish(base), arg))

    def operand(self):
        ch = self.peek()
        if ch == '(':
            g = self.paren()
            return g[1]
        if ch == '〖':
            return self.primary()[1]
        out = []
        if ch in '-−+±':
            out.append(C(norm_char(ch)))
            self.i += 1
            ch = self.peek()
        if ch is None:
            raise MathError('bad_math', self.i, 'a script needs its argument.')
        if ch == '(':
            out.append(self.finish(self.paren()))
            return out
        if is_alnum(ch):
            while self.peek() is not None and is_alnum(self.peek()):
                out.append(C(norm_char(self.peek())))
                self.i += 1
            while self.peek() is not None and self.peek() in ACCENT_MARKS:
                last = out.pop()
                out.append(('acc', ACCENT_MARKS[self.peek()], [last]))
                self.i += 1
            return out
        p = self.primary()
        if p[0] in ('op', 'sp', 'slash'):
            raise MathError('bad_math', self.i - 1, 'a script needs its argument.')
        out.append(self.finish(p))
        return out

    def paren(self):
        pos = self.i
        self.i += 1
        inner = self.row((')',))
        if self.peek() != ')':
            raise MathError('unbalanced', pos, '"(" is not closed.')
        self.i += 1
        return ('paren', inner)

    def has_closer(self, opener, closer):
        depth = 0
        for k in range(self.i + 1, len(self.s)):
            c = self.s[k]
            if c in '()〖〗' and c not in (opener, closer):
                if c in '(〖':
                    depth += 1
                else:
                    if depth == 0:
                        return False
                    depth -= 1
                continue
            if depth == 0:
                if c == closer:
                    return True
                if c in '&@':
                    return False
        return False

    def primary(self):
        ch = self.s[self.i]
        pos = self.i
        if ch == ' ' or ch == '\u2061' or ch == '\u00a0':
            self.i += 1
            return ('sp',)
        if ch == '▒':
            self.i += 1
            return ('sp',)
        if ch in UM_OPERATORS:
            self.i += 1
            return ('op', norm_char(ch))
        if ch == '(':
            return self.paren()
        if ch == '〖':
            self.i += 1
            inner = self.row(('〗',))
            if self.peek() != '〗':
                raise MathError('unbalanced', pos, '"〖" is not closed.')
            self.i += 1
            return ('grp', inner)
        if ch in OPEN_CLOSE:
            closer = OPEN_CLOSE[ch]
            if not self.has_closer(ch, closer):
                raise MathError('unbalanced', pos, '"%s" is not closed: brackets come in pairs.' % ch)
            self.i += 1
            inner = self.row((closer,))
            self.i += 1
            return ('d', ch, closer, inner)
        if ch in '|‖':
            if self.has_closer(ch, ch):
                self.i += 1
                inner = self.row((ch,))
                self.i += 1
                return ('d', ch, ch, inner)
            self.i += 1
            return ('op', ch)
        if ch in '√∛∜':
            self.i += 1
            if ch == '√' and self.peek() == '(':
                inner = self.paren()[1]
                deg = None
                for k, it in enumerate(inner):
                    if it == ('op', '&') or it == C('&'):
                        deg, inner = inner[:k], inner[k + 1:]
                        break
                return ('rad', deg, inner)
            if self.peek() is None or self.peek() in ' ':
                raise MathError('bad_math', pos, '"%s" needs what it is the root of right after it.' % ch)
            body = self.operand()
            deg = None if ch == '√' else [C('3' if ch == '∛' else '4')]
            return ('rad', deg, body)
        if ch in NARY_CHARS:
            self.i += 1
            return ('nary', (('chr', ch),))
        if ch == '■':
            self.i += 1
            if self.peek() != '(':
                raise MathError('bad_math', pos, '"■" is followed by its cells in parentheses: ■(a&b@c&d).')
            start = self.i
            self.i += 1
            rows = [[]]
            while True:
                cell = self.row(('&', '@', ')'))
                rows[-1].append(cell)
                c = self.peek()
                if c is None:
                    raise MathError('unbalanced', start, '"■(" is not closed.')
                self.i += 1
                if c == '&':
                    continue
                if c == '@':
                    rows.append([])
                    continue
                break
            return ('m', rows)
        if ch in '&@':
            raise MathError('bad_math', pos, '"%s" separates the cells of a matrix only.' % ch)
        if ch in '¯▁':
            self.i += 1
            if self.peek() != '(':
                raise MathError('bad_math', pos, '"%s" is followed by what it is over or under in parentheses.' % ch)
            inner = self.paren()[1]
            return ('acc', 'bar', inner) if ch == '¯' else ('under', inner)
        prev = self.s[self.i - 1] if self.i else ''
        if ch.isascii() and ch.isalpha() and not (prev.isascii() and prev.isalpha()):
            j = self.i
            while j < len(self.s) and self.s[j].isascii() and self.s[j].isalpha():
                j += 1
            word = self.s[self.i:j]
            if word in FUNCS:
                self.i = j
                return ('fn', word)
        self.i += 1
        return C(norm_char(ch))

    def finish(self, it):
        if it[0] == 'paren':
            return ('d', '(', ')', it[1])
        if it[0] == 'op':
            return C(it[1])
        return it

    def build(self, items):
        k = 0
        while k < len(items):
            it = items[k]
            if it[0] != 'slash':
                k += 1
                continue
            a = k
            while a > 0 and items[a - 1][0] not in ('op', 'sp', 'slash'):
                a -= 1
            b = k + 1
            while b < len(items) and items[b][0] not in ('op', 'sp', 'slash'):
                b += 1
            num, den = items[a:k], items[k + 1:b]
            if not num or not den:
                raise MathError('bad_math', it[2], '"%s" needs what comes before and after it, with no space.' %
                                ('/' if it[1] else '¦'))
            node = ('frac', self.operand_row(num), self.operand_row(den), it[1])
            items[a:b] = [node]
            k = a + 1
        return [self.finish(it) for it in items]

    def operand_row(self, run):
        if len(run) == 1 and run[0][0] in ('paren', 'grp'):
            return run[0][1]
        return [self.finish(it) for it in run]


def parse_math(body, cand):
    if cand == 'A':
        return Latex(body).parse()
    return UnicodeMath(body).parse()


def flatten(row):
    out = []
    for it in row:
        if it[0] == 'grp':
            out.extend(flatten(it[1]))
        else:
            out.append(it)
    return out


def norm_row(row):
    out = []
    for it in flatten(row):
        n = norm_node(it)
        if n is None:
            continue
        if isinstance(n, list):
            out.extend(n)
        else:
            out.append(n)
    return tuple(out)


def single(row):
    r = norm_row(row)
    return r[0] if len(r) == 1 else None


def norm_node(it):
    k = it[0]
    if k == 'sp':
        return None
    if k == 'c':
        c = norm_char(it[1])
        if c in ('', ' ', '\u2061', '\u00a0', '▒'):
            return None
        return ('c', c)
    if k == 'op':
        return ('c', norm_char(it[1]))
    if k == 'fn':
        return ('fn', it[1])
    if k == 'frac':
        return ('frac', norm_row(it[1]), norm_row(it[2]), it[3])
    if k == 'rad':
        deg = norm_row(it[1]) if it[1] else ()
        if deg == (('c', '2'),):
            deg = ()
        return ('rad', deg, norm_row(it[2]))
    if k == 'nary':
        lims = dict(it[1])
        return ('nary', lims['chr'], norm_row(lims.get('sub') or []), norm_row(lims.get('sup') or []))
    if k == 'd':
        return ('d', norm_char(it[1]), norm_char(it[2]), norm_row(it[3]))
    if k == 'acc':
        return ('acc', it[1], norm_row(it[2]))
    if k == 'under':
        return ('under', norm_row(it[1]))
    if k == 'm':
        rows = [tuple(norm_row(c) for c in r) for r in it[1]]
        return ('m', tuple(rows))
    if k in ('sup', 'sub', 'subsup'):
        base = norm_base(it[1])
        if k == 'subsup':
            sub, sup = norm_row(it[2]), norm_row(it[3])
        elif k == 'sub':
            sub, sup = norm_row(it[2]), ()
        else:
            sub, sup = (), norm_row(it[2])
        if isinstance(base, tuple) and base and base[0] in ('sub', 'sup', 'subsup') and len(base) == 4:
            if not (sub and base[2]) and not (sup and base[3]):
                sub, sup = sub or base[2], sup or base[3]
                base = base[1]
        if sup == (('c', '′'),) and not sub:
            return [base, ('c', '′')] if base is not None else [('c', '′')]
        return ('script', base, sub, sup)
    if k in ('paren',):
        return ('d', '(', ')', norm_row(it[1]))
    raise ValueError(it)


def norm_base(b):
    if b[0] == 'grp':
        r = norm_row(b[1])
        if len(r) == 1:
            b2 = r[0]
        else:
            return ('row', r)
    else:
        b2 = norm_node(b)
    if isinstance(b2, list):
        return ('row', tuple(b2))
    if b2 is not None and b2[0] == 'script':
        return ('sub' if b2[3] == () else 'sup' if b2[2] == () else 'subsup', b2[1], b2[2], b2[3])
    return b2


def tree(body, cand):
    return norm_row(parse_math(body, cand))


def show(t):
    if isinstance(t, tuple) and t and t[0] == 'c':
        return t[1]
    if isinstance(t, tuple) and all(isinstance(x, tuple) for x in t):
        return ''.join(show(x) for x in t)
    if isinstance(t, tuple):
        k = t[0]
        if k == 'fn':
            return t[1] + ' '
        if k == 'frac':
            return '(%s)%s(%s)' % (show(t[1]), '/' if t[3] else '¦', show(t[2]))
        if k == 'rad':
            return '√(%s%s)' % (show(t[1]) + '&' if t[1] else '', show(t[2]))
        if k == 'nary':
            return '%s_(%s)^(%s) ' % (t[1], show(t[2]), show(t[3]))
        if k == 'd':
            return '%s%s%s' % (t[1], show(t[3]), t[2])
        if k == 'acc':
            return '%s(%s)' % (t[1], show(t[2]))
        if k == 'under':
            return 'under(%s)' % show(t[1])
        if k == 'm':
            return '■(%s)' % '@'.join('&'.join(show(c) for c in r) for r in t[1])
        if k == 'script':
            b = show(t[1]) if t[1] is not None else ''
            return '{%s}%s%s' % (b, '_(%s)' % show(t[2]) if t[2] else '', '^(%s)' % show(t[3]) if t[3] else '')
        if k in ('sub', 'sup', 'subsup'):
            return show(('script',) + t[1:])
        if k == 'row':
            return show(t[1])
    return str(t)
