//! Line-based lexer for `.mst` sheets with 1-based line and character-column tracking.

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Word(String),
    Quoted(String),
    UnclosedQuote(String),
    Pipe,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn as_word(&self) -> Option<&str> {
        match &self.kind {
            TokenKind::Word(word) => Some(word.as_str()),
            TokenKind::Quoted(_) | TokenKind::UnclosedQuote(_) | TokenKind::Pipe => None,
        }
    }

    pub fn text_lossy(&self) -> &str {
        match &self.kind {
            TokenKind::Word(text) | TokenKind::Quoted(text) | TokenKind::UnclosedQuote(text) => {
                text.as_str()
            }
            TokenKind::Pipe => "|",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Statement {
    pub line: usize,
    pub tokens: Vec<Token>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommentedStatement {
    pub stmt: Statement,
    pub leading_comments: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tokenized {
    pub statements: Vec<CommentedStatement>,
    pub trailing_comments: Vec<String>,
}

/// Splits `text` into non-empty, non-comment statement lines with 1-based character columns.
pub(crate) fn tokenize(text: &str) -> Vec<Statement> {
    let mut statements = Vec::new();
    for (index, raw_line) in text.split('\n').enumerate() {
        let line_num = index + 1;
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if let Some(stmt) = tokenize_line(line_num, line) {
            statements.push(stmt);
        }
    }
    statements
}

/// Splits `text` into statements while keeping full-line `#` comments attached to the following
/// statement (or as trailing comments at the end of the file).
pub(crate) fn tokenize_with_comments(text: &str) -> Tokenized {
    let mut statements = Vec::new();
    let mut pending_comments = Vec::new();
    for (index, raw_line) in text.split('\n').enumerate() {
        let line_num = index + 1;
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('#') {
            pending_comments.push(trimmed.to_owned());
            continue;
        }
        if let Some(stmt) = tokenize_line(line_num, line) {
            statements.push(CommentedStatement {
                stmt,
                leading_comments: std::mem::take(&mut pending_comments),
            });
        }
    }
    Tokenized {
        statements,
        trailing_comments: pending_comments,
    }
}

fn tokenize_line(line_num: usize, line: &str) -> Option<Statement> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    let mut chars = line.char_indices().peekable();
    let mut tokens = Vec::new();
    let mut col = 1usize;

    while let Some(&(_, ch)) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            col += 1;
            continue;
        }
        if ch == '|' {
            tokens.push(Token {
                kind: TokenKind::Pipe,
                line: line_num,
                column: col,
            });
            chars.next();
            col += 1;
            continue;
        }
        if ch == '"' {
            tokens.push(scan_quoted(line_num, &mut col, &mut chars));
            continue;
        }
        tokens.push(scan_word(line_num, &mut col, &mut chars));
    }

    (!tokens.is_empty()).then_some(Statement {
        line: line_num,
        tokens,
    })
}

fn scan_quoted(
    line_num: usize,
    col: &mut usize,
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
) -> Token {
    let start_col = *col;
    chars.next();
    *col += 1;
    let mut text = String::new();
    for (_, ch) in chars.by_ref() {
        *col += 1;
        if ch == '"' {
            return Token {
                kind: TokenKind::Quoted(text),
                line: line_num,
                column: start_col,
            };
        }
        text.push(ch);
    }
    Token {
        kind: TokenKind::UnclosedQuote(text),
        line: line_num,
        column: start_col,
    }
}

fn scan_word(
    line_num: usize,
    col: &mut usize,
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
) -> Token {
    let start_col = *col;
    let mut word = String::new();
    while let Some(&(_, ch)) = chars.peek() {
        if ch.is_whitespace() || ch == '|' || ch == '"' {
            break;
        }
        word.push(ch);
        chars.next();
        *col += 1;
    }
    Token {
        kind: TokenKind::Word(word),
        line: line_num,
        column: start_col,
    }
}
