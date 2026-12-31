#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Normal,
    Keyword,
    Type,
    Number,
    String,
    Comment,
    Operator,
    Function,
    Constant,
    Punctuation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: TokenKind,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Language {
    Plain,
    Rust,
    Python,
    C,
    Cpp,
    JavaScript,
    TypeScript,
    Go,
    Lua,
    Shell,
    Java,
    Kotlin,
    Ruby,
    Haskell,
    Sql,
    Html,
    Css,
    Json,
    Yaml,
    Toml,
    Markdown,
    Makefile,
    Dockerfile,
}

impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Language::Plain => "Plain",
            Language::Rust => "Rust",
            Language::Python => "Python",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::Go => "Go",
            Language::Lua => "Lua",
            Language::Shell => "Shell",
            Language::Java => "Java",
            Language::Kotlin => "Kotlin",
            Language::Ruby => "Ruby",
            Language::Haskell => "Haskell",
            Language::Sql => "SQL",
            Language::Html => "HTML",
            Language::Css => "CSS",
            Language::Json => "JSON",
            Language::Yaml => "YAML",
            Language::Toml => "TOML",
            Language::Markdown => "Markdown",
            Language::Makefile => "Makefile",
            Language::Dockerfile => "Dockerfile",
        }
    }

    pub fn from_filename(name: &str) -> Language {
        let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
        match base {
            "Makefile" | "makefile" | "GNUmakefile" => return Language::Makefile,
            "Dockerfile" | "dockerfile" => return Language::Dockerfile,
            _ => {}
        }
        let ext = match base.rfind('.') {
            Some(pos) => &base[pos..],
            None => "",
        };
        match ext.to_lowercase().as_str() {
            ".rs" => Language::Rust,
            ".py" | ".pyw" => Language::Python,
            ".c" | ".h" => Language::C,
            ".cpp" | ".hpp" | ".cc" | ".cxx" | ".c++" | ".hxx" | ".hh" => Language::Cpp,
            ".js" | ".mjs" | ".cjs" | ".jsx" => Language::JavaScript,
            ".ts" | ".tsx" => Language::TypeScript,
            ".go" => Language::Go,
            ".lua" => Language::Lua,
            ".sh" | ".bash" | ".zsh" | ".fish" | ".ksh" => Language::Shell,
            ".java" => Language::Java,
            ".kt" | ".kts" => Language::Kotlin,
            ".rb" => Language::Ruby,
            ".hs" => Language::Haskell,
            ".sql" => Language::Sql,
            ".html" | ".htm" | ".xml" => Language::Html,
            ".css" | ".scss" | ".sass" | ".less" => Language::Css,
            ".json" => Language::Json,
            ".yaml" | ".yml" => Language::Yaml,
            ".toml" => Language::Toml,
            ".md" | ".markdown" => Language::Markdown,
            _ => Language::Plain,
        }
    }
}

struct LangDef {
    keywords: &'static [&'static str],
    types: &'static [&'static str],
    constants: &'static [&'static str],
    line_comments: &'static [&'static str],
    block_comment: Option<(&'static str, &'static str)>,
    string_chars: &'static [char],
    triple_strings: bool,
    lifetime_aware: bool,
}

fn lang_def(lang: Language) -> LangDef {
    match lang {
        Language::Rust => LangDef {
            keywords: &[
                "fn",
                "let",
                "mut",
                "if",
                "else",
                "match",
                "struct",
                "enum",
                "impl",
                "trait",
                "pub",
                "use",
                "mod",
                "const",
                "static",
                "for",
                "while",
                "loop",
                "return",
                "break",
                "continue",
                "as",
                "in",
                "where",
                "self",
                "Self",
                "super",
                "crate",
                "unsafe",
                "async",
                "await",
                "dyn",
                "move",
                "ref",
                "type",
                "extern",
                "macro_rules",
                "yield",
                "box",
            ],
            types: &[
                "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128",
                "usize", "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result",
                "Box", "Rc", "Arc", "HashMap", "HashSet", "BTreeMap", "BTreeSet",
            ],
            constants: &["true", "false"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: true,
        },
        Language::Python => LangDef {
            keywords: &[
                "def", "class", "if", "else", "elif", "for", "while", "return", "import", "from",
                "try", "except", "finally", "with", "as", "pass", "lambda", "True", "False",
                "None", "break", "continue", "and", "or", "not", "is", "in", "yield", "assert",
                "raise", "global", "nonlocal", "async", "await", "del",
            ],
            types: &[
                "int", "float", "str", "bool", "list", "dict", "set", "tuple", "bytes",
            ],
            constants: &["True", "False", "None"],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: true,
            lifetime_aware: false,
        },
        Language::C => LangDef {
            keywords: &[
                "if", "else", "for", "while", "do", "switch", "case", "default", "break",
                "continue", "return", "goto", "sizeof", "struct", "union", "enum", "typedef",
                "const", "static", "extern", "register", "volatile", "inline", "true", "false",
            ],
            types: &[
                "int", "char", "float", "double", "void", "long", "short", "unsigned", "signed",
                "size_t", "ssize_t", "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t",
                "uint16_t", "uint32_t", "uint64_t", "bool",
            ],
            constants: &["NULL", "true", "false"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Cpp => LangDef {
            keywords: &[
                "if",
                "else",
                "for",
                "while",
                "do",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "return",
                "goto",
                "sizeof",
                "struct",
                "union",
                "enum",
                "typedef",
                "const",
                "static",
                "extern",
                "volatile",
                "class",
                "public",
                "private",
                "protected",
                "virtual",
                "override",
                "final",
                "template",
                "typename",
                "namespace",
                "using",
                "new",
                "delete",
                "this",
                "operator",
                "friend",
                "inline",
                "explicit",
                "try",
                "catch",
                "throw",
                "auto",
                "nullptr",
                "true",
                "false",
                "constexpr",
                "consteval",
                "constinit",
                "noexcept",
                "decltype",
                "co_await",
                "co_return",
                "co_yield",
                "mutable",
            ],
            types: &[
                "int",
                "char",
                "float",
                "double",
                "void",
                "long",
                "short",
                "unsigned",
                "signed",
                "bool",
                "size_t",
                "wchar_t",
                "char8_t",
                "char16_t",
                "char32_t",
                "string",
                "vector",
                "map",
                "set",
                "unordered_map",
                "unordered_set",
                "shared_ptr",
                "unique_ptr",
                "weak_ptr",
            ],
            constants: &["nullptr", "true", "false", "NULL"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::JavaScript => LangDef {
            keywords: &[
                "if",
                "else",
                "for",
                "while",
                "do",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "return",
                "function",
                "class",
                "const",
                "let",
                "var",
                "new",
                "delete",
                "typeof",
                "instanceof",
                "in",
                "of",
                "this",
                "true",
                "false",
                "null",
                "undefined",
                "try",
                "catch",
                "finally",
                "throw",
                "async",
                "await",
                "yield",
                "export",
                "import",
                "from",
                "as",
                "extends",
                "super",
                "static",
                "get",
                "set",
            ],
            types: &[
                "Array", "Object", "String", "Number", "Boolean", "Promise", "Map", "Set",
            ],
            constants: &["true", "false", "null", "undefined", "NaN", "Infinity"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\'', '`'],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::TypeScript => LangDef {
            keywords: &[
                "if",
                "else",
                "for",
                "while",
                "do",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "return",
                "function",
                "class",
                "const",
                "let",
                "var",
                "new",
                "delete",
                "typeof",
                "instanceof",
                "in",
                "of",
                "this",
                "true",
                "false",
                "null",
                "undefined",
                "try",
                "catch",
                "finally",
                "throw",
                "async",
                "await",
                "yield",
                "export",
                "import",
                "from",
                "as",
                "extends",
                "super",
                "static",
                "get",
                "set",
                "type",
                "interface",
                "enum",
                "namespace",
                "module",
                "declare",
                "readonly",
                "public",
                "private",
                "protected",
                "abstract",
                "implements",
                "keyof",
                "infer",
                "is",
                "asserts",
                "satisfies",
            ],
            types: &[
                "number", "string", "boolean", "any", "void", "never", "unknown", "object",
                "Array", "Object", "String", "Number", "Boolean", "Promise", "Map", "Set",
            ],
            constants: &["true", "false", "null", "undefined", "NaN", "Infinity"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\'', '`'],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Go => LangDef {
            keywords: &[
                "package",
                "import",
                "func",
                "var",
                "const",
                "type",
                "struct",
                "interface",
                "map",
                "chan",
                "if",
                "else",
                "for",
                "range",
                "return",
                "break",
                "continue",
                "switch",
                "case",
                "default",
                "fallthrough",
                "go",
                "defer",
                "select",
                "true",
                "false",
                "nil",
                "make",
                "new",
                "len",
                "cap",
                "append",
                "delete",
                "copy",
                "close",
                "panic",
                "recover",
            ],
            types: &[
                "bool",
                "string",
                "int",
                "int8",
                "int16",
                "int32",
                "int64",
                "uint",
                "uint8",
                "uint16",
                "uint32",
                "uint64",
                "uintptr",
                "byte",
                "rune",
                "float32",
                "float64",
                "complex64",
                "complex128",
                "error",
                "any",
            ],
            constants: &["true", "false", "nil", "iota"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\'', '`'],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Lua => LangDef {
            keywords: &[
                "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto",
                "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true",
                "until", "while",
            ],
            types: &[],
            constants: &["true", "false", "nil"],
            line_comments: &["--"],
            block_comment: Some(("--[[", "]]")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Shell => LangDef {
            keywords: &[
                "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case",
                "esac", "function", "in", "export", "local", "return", "exit", "echo", "read",
                "source", "set", "unset", "alias", "unalias", "shift", "break", "continue", "true",
                "false",
            ],
            types: &[],
            constants: &["true", "false"],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Java => LangDef {
            keywords: &[
                "class",
                "interface",
                "extends",
                "implements",
                "public",
                "private",
                "protected",
                "static",
                "final",
                "abstract",
                "synchronized",
                "volatile",
                "transient",
                "native",
                "if",
                "else",
                "for",
                "while",
                "do",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "return",
                "new",
                "this",
                "super",
                "true",
                "false",
                "null",
                "try",
                "catch",
                "finally",
                "throw",
                "throws",
                "package",
                "import",
                "instanceof",
                "enum",
                "record",
                "sealed",
                "permits",
                "var",
            ],
            types: &[
                "void",
                "int",
                "long",
                "short",
                "byte",
                "char",
                "float",
                "double",
                "boolean",
                "String",
                "Object",
                "Integer",
                "Long",
                "Double",
                "Boolean",
                "List",
                "Map",
                "Set",
                "ArrayList",
                "HashMap",
                "HashSet",
            ],
            constants: &["true", "false", "null"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Kotlin => LangDef {
            keywords: &[
                "package",
                "import",
                "class",
                "interface",
                "object",
                "fun",
                "val",
                "var",
                "if",
                "else",
                "for",
                "while",
                "do",
                "when",
                "return",
                "break",
                "continue",
                "try",
                "catch",
                "finally",
                "throw",
                "true",
                "false",
                "null",
                "this",
                "super",
                "is",
                "as",
                "in",
                "out",
                "by",
                "open",
                "final",
                "abstract",
                "override",
                "private",
                "public",
                "protected",
                "internal",
                "companion",
                "data",
                "sealed",
                "enum",
                "lateinit",
                "suspend",
                "inline",
                "crossinline",
                "noinline",
                "reified",
                "tailrec",
                "operator",
                "infix",
                "external",
                "vararg",
                "const",
            ],
            types: &[
                "Int",
                "Long",
                "Short",
                "Byte",
                "Char",
                "Float",
                "Double",
                "Boolean",
                "String",
                "Any",
                "Unit",
                "Nothing",
                "List",
                "Map",
                "Set",
                "Array",
                "MutableList",
                "MutableMap",
                "MutableSet",
                "Pair",
                "Triple",
            ],
            constants: &["true", "false", "null"],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Ruby => LangDef {
            keywords: &[
                "def", "class", "module", "if", "elsif", "else", "unless", "for", "while", "until",
                "case", "when", "return", "break", "next", "redo", "retry", "yield", "begin",
                "rescue", "ensure", "end", "do", "then", "in", "and", "or", "not", "true", "false",
                "nil", "self", "super", "alias", "undef", "raise",
            ],
            types: &[],
            constants: &["true", "false", "nil"],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Haskell => LangDef {
            keywords: &[
                "case", "class", "data", "default", "deriving", "do", "else", "forall", "foreign",
                "if", "import", "in", "infix", "infixl", "infixr", "instance", "let", "module",
                "newtype", "of", "then", "type", "where", "true", "false",
            ],
            types: &[
                "Int", "Integer", "Float", "Double", "Bool", "Char", "String", "Maybe", "Either",
                "IO", "List",
            ],
            constants: &["True", "False"],
            line_comments: &["--"],
            block_comment: Some(("{-", "-}")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Sql => LangDef {
            keywords: &[
                "SELECT",
                "FROM",
                "WHERE",
                "INSERT",
                "INTO",
                "VALUES",
                "UPDATE",
                "SET",
                "DELETE",
                "CREATE",
                "TABLE",
                "DROP",
                "ALTER",
                "INDEX",
                "VIEW",
                "TRIGGER",
                "PROCEDURE",
                "FUNCTION",
                "JOIN",
                "INNER",
                "LEFT",
                "RIGHT",
                "OUTER",
                "FULL",
                "ON",
                "AS",
                "AND",
                "OR",
                "NOT",
                "NULL",
                "IS",
                "IN",
                "BETWEEN",
                "LIKE",
                "ORDER",
                "BY",
                "GROUP",
                "HAVING",
                "LIMIT",
                "OFFSET",
                "DISTINCT",
                "UNION",
                "ALL",
                "CASE",
                "WHEN",
                "THEN",
                "ELSE",
                "END",
                "TRUE",
                "FALSE",
                "PRIMARY",
                "KEY",
                "FOREIGN",
                "REFERENCES",
                "CONSTRAINT",
                "UNIQUE",
                "DEFAULT",
                "CHECK",
            ],
            types: &[
                "INTEGER",
                "INT",
                "BIGINT",
                "SMALLINT",
                "DECIMAL",
                "NUMERIC",
                "FLOAT",
                "REAL",
                "DOUBLE",
                "CHAR",
                "VARCHAR",
                "TEXT",
                "DATE",
                "TIME",
                "TIMESTAMP",
                "BOOLEAN",
                "BLOB",
            ],
            constants: &["NULL", "TRUE", "FALSE"],
            line_comments: &["--"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['\'', '"'],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Html => LangDef {
            keywords: &[],
            types: &[],
            constants: &[],
            line_comments: &[],
            block_comment: Some(("<!--", "-->")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Css => LangDef {
            keywords: &[],
            types: &[],
            constants: &[],
            line_comments: &["//"],
            block_comment: Some(("/*", "*/")),
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Json => LangDef {
            keywords: &["true", "false", "null"],
            types: &[],
            constants: &["true", "false", "null"],
            line_comments: &[],
            block_comment: None,
            string_chars: &['"'],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Yaml => LangDef {
            keywords: &["true", "false", "null", "yes", "no"],
            types: &[],
            constants: &["true", "false", "null"],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Toml => LangDef {
            keywords: &["true", "false"],
            types: &[],
            constants: &["true", "false"],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: true,
            lifetime_aware: false,
        },
        Language::Markdown => LangDef {
            keywords: &[],
            types: &[],
            constants: &[],
            line_comments: &[],
            block_comment: None,
            string_chars: &['`'],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Makefile => LangDef {
            keywords: &[
                "ifeq", "ifneq", "ifdef", "ifndef", "else", "endif", "include", "define", "endef",
                "export", "unexport", "override",
            ],
            types: &[],
            constants: &[],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Dockerfile => LangDef {
            keywords: &[
                "FROM",
                "RUN",
                "CMD",
                "LABEL",
                "EXPOSE",
                "ENV",
                "ADD",
                "COPY",
                "ENTRYPOINT",
                "VOLUME",
                "USER",
                "WORKDIR",
                "ARG",
                "ONBUILD",
                "STOPSIGNAL",
                "HEALTHCHECK",
                "SHELL",
            ],
            types: &[],
            constants: &[],
            line_comments: &["#"],
            block_comment: None,
            string_chars: &['"', '\''],
            triple_strings: false,
            lifetime_aware: false,
        },
        Language::Plain => LangDef {
            keywords: &[],
            types: &[],
            constants: &[],
            line_comments: &[],
            block_comment: None,
            string_chars: &[],
            triple_strings: false,
            lifetime_aware: false,
        },
    }
}

pub fn tokenize_all(lines: &[String], lang: Language) -> Vec<Vec<Span>> {
    if matches!(lang, Language::Plain) {
        return vec![Vec::new(); lines.len()];
    }
    let def = lang_def(lang);
    let mut result = Vec::with_capacity(lines.len());
    let mut in_block_comment: Option<&'static str> = None;
    let mut in_triple_string: Option<&'static str> = None;
    for line in lines {
        let spans = tokenize_line(line, &def, &mut in_block_comment, &mut in_triple_string);
        result.push(spans);
    }
    result
}

pub fn tokenize_line_standalone(line: &str, lang: Language) -> Vec<Span> {
    if matches!(lang, Language::Plain) {
        return Vec::new();
    }
    let def = lang_def(lang);
    let mut in_block = None;
    let mut in_triple = None;
    tokenize_line(line, &def, &mut in_block, &mut in_triple)
}

fn tokenize_line(
    line: &str,
    def: &LangDef,
    in_block_comment: &mut Option<&'static str>,
    in_triple_string: &mut Option<&'static str>,
) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    if let Some(end) = *in_block_comment {
        if let Some(pos) = line.find(end) {
            let end_pos = pos + end.len();
            spans.push(Span {
                start: 0,
                end: end_pos,
                kind: TokenKind::Comment,
            });
            i = end_pos;
            *in_block_comment = None;
        } else {
            if len > 0 {
                spans.push(Span {
                    start: 0,
                    end: len,
                    kind: TokenKind::Comment,
                });
            }
            return spans;
        }
    }

    if let Some(delim) = *in_triple_string {
        if let Some(pos) = line.find(delim) {
            let end_pos = pos + delim.len();
            spans.push(Span {
                start: 0,
                end: end_pos,
                kind: TokenKind::String,
            });
            i = end_pos;
            *in_triple_string = None;
        } else {
            if len > 0 {
                spans.push(Span {
                    start: 0,
                    end: len,
                    kind: TokenKind::String,
                });
            }
            return spans;
        }
    }

    while i < len {
        if !line.is_char_boundary(i) {
            i += 1;
            continue;
        }

        let mut consumed = false;
        for marker in def.line_comments {
            if line[i..].starts_with(marker) {
                spans.push(Span {
                    start: i,
                    end: len,
                    kind: TokenKind::Comment,
                });
                return spans;
            }
        }

        if let Some((start_m, end_m)) = def.block_comment {
            if line[i..].starts_with(start_m) {
                let after = i + start_m.len();
                if let Some(pos) = line[after..].find(end_m) {
                    let end_pos = after + pos + end_m.len();
                    spans.push(Span {
                        start: i,
                        end: end_pos,
                        kind: TokenKind::Comment,
                    });
                    i = end_pos;
                    consumed = true;
                } else {
                    spans.push(Span {
                        start: i,
                        end: len,
                        kind: TokenKind::Comment,
                    });
                    *in_block_comment = Some(end_m);
                    return spans;
                }
            }
        }
        if consumed {
            continue;
        }

        if def.triple_strings {
            if line[i..].starts_with("\"\"\"") {
                let delim = "\"\"\"";
                let after = i + delim.len();
                if let Some(pos) = line[after..].find(delim) {
                    let end_pos = after + pos + delim.len();
                    spans.push(Span {
                        start: i,
                        end: end_pos,
                        kind: TokenKind::String,
                    });
                    i = end_pos;
                } else {
                    spans.push(Span {
                        start: i,
                        end: len,
                        kind: TokenKind::String,
                    });
                    *in_triple_string = Some(delim);
                    return spans;
                }
                continue;
            }
            if line[i..].starts_with("'''") {
                let delim = "'''";
                let after = i + delim.len();
                if let Some(pos) = line[after..].find(delim) {
                    let end_pos = after + pos + delim.len();
                    spans.push(Span {
                        start: i,
                        end: end_pos,
                        kind: TokenKind::String,
                    });
                    i = end_pos;
                } else {
                    spans.push(Span {
                        start: i,
                        end: len,
                        kind: TokenKind::String,
                    });
                    *in_triple_string = Some(delim);
                    return spans;
                }
                continue;
            }
        }

        let b = bytes[i];

        if def.string_chars.contains(&(b as char)) {
            if b == b'\'' && def.lifetime_aware {
                let mut end = i + 1;
                while end < len && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                    end += 1;
                }
                if end > i + 1 && (end >= len || bytes[end] != b'\'') {
                    spans.push(Span {
                        start: i,
                        end,
                        kind: TokenKind::Type,
                    });
                    i = end;
                    continue;
                }
            }
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            spans.push(Span {
                start,
                end: i,
                kind: TokenKind::String,
            });
            continue;
        }

        if b.is_ascii_digit() {
            let start = i;
            let radix = if i + 1 < len && bytes[i] == b'0' {
                match bytes[i + 1] {
                    b'x' | b'X' => Some(16u32),
                    b'b' | b'B' => Some(2u32),
                    b'o' | b'O' => Some(8u32),
                    _ => None,
                }
            } else {
                None
            };

            if let Some(r) = radix {
                i += 2;
                while i < len {
                    let c = bytes[i];
                    let valid = match r {
                        16 => c.is_ascii_hexdigit() || c == b'_',
                        2 => c == b'0' || c == b'1' || c == b'_',
                        8 => (b'0'..=b'7').contains(&c) || c == b'_',
                        _ => false,
                    };
                    if !valid {
                        break;
                    }
                    i += 1;
                }
            } else {
                while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    i += 1;
                }
                if i < len && bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                        i += 1;
                    }
                }
                if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
                    let mut j = i + 1;
                    if j < len && (bytes[j] == b'+' || bytes[j] == b'-') {
                        j += 1;
                    }
                    if j < len && bytes[j].is_ascii_digit() {
                        i = j;
                        while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                            i += 1;
                        }
                    }
                }
            }

            spans.push(Span {
                start,
                end: i,
                kind: TokenKind::Number,
            });
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let kind = if def.constants.contains(&word) {
                Some(TokenKind::Constant)
            } else if def.keywords.contains(&word) {
                Some(TokenKind::Keyword)
            } else if def.types.contains(&word) {
                Some(TokenKind::Type)
            } else if i < len && bytes[i] == b'(' {
                Some(TokenKind::Function)
            } else {
                None
            };
            if let Some(k) = kind {
                spans.push(Span {
                    start,
                    end: i,
                    kind: k,
                });
            }
            continue;
        }

        if matches!(
            b,
            b'+' | b'-'
                | b'*'
                | b'/'
                | b'%'
                | b'='
                | b'<'
                | b'>'
                | b'!'
                | b'&'
                | b'|'
                | b'^'
                | b'~'
                | b'?'
        ) {
            spans.push(Span {
                start: i,
                end: i + 1,
                kind: TokenKind::Operator,
            });
            i += 1;
            continue;
        }

        if matches!(
            b,
            b':' | b';' | b',' | b'.' | b'(' | b')' | b'{' | b'}' | b'[' | b']'
        ) {
            spans.push(Span {
                start: i,
                end: i + 1,
                kind: TokenKind::Punctuation,
            });
            i += 1;
            continue;
        }

        let ch = line[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }

    spans
}
