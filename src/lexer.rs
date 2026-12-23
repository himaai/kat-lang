use::std::process::exit;

#[derive(Debug)]
pub struct Token<'a> {
    pub string: &'a str,
    pub row: usize,
    pub col: usize,
    pub file: &'a str,
    pub token_type: TokenType,
}

#[derive(Debug, Eq, PartialEq)]
pub enum TokenType {
    Keyword,
    Identifier,
    Punctuation,
    NumberLiteral,
    StringLiteral
}

pub fn lex<'a>(text: &'a str, file: &'a str) -> Vec<Token<'a>> {
    let (mut row, mut col) = (1, 1);
    let mut tokens = Vec::new();
    let mut text = text;

    while !text.is_empty() {
        let (prev_row, prev_col) = (row, col);
        text = {
            if let Some(text) = parse_comment(text, &mut row, &mut col) {
                text
            } else if let Some(text) = parse_comment_block(text, &mut row, &mut col) {
                text
            } else if let Some((text, string)) = parse_punctuation(text, &mut col) {
                tokens.push(
                    Token {
                        string, row: prev_row, col: prev_col, file,
                        token_type: TokenType::Punctuation,
                    }
                );
                text
            } else if let Some((text, string)) = parse_keyword_or_identifier(text, &mut col) {
                tokens.push(
                    if let Some(string) = into_keyword(string) {
                        Token {
                            string, row: prev_row, col: prev_col, file,
                            token_type: TokenType::Keyword,
                        }
                    } else {
                        Token {
                            string, row: prev_row, col: prev_col, file,
                            token_type: TokenType::Identifier,
                        }
                    }
                );
                text
            } else if let Some((text, string)) = parse_number_literal(text, &mut col) {
                tokens.push(
                    Token {
                        string, row: prev_row, col: prev_col, file,
                        token_type: TokenType::NumberLiteral,
                    }
                );
                text
            } else if let Some((text, string)) = parse_string_literal(text, &mut row, &mut col, file) {
                tokens.push(
                    Token {
                        string, row: prev_row, col: prev_col, file,
                        token_type: TokenType::StringLiteral,
                    }
                );
                text
            } else if let Some(text) = parse_whitespace(text, &mut row, &mut col) {
                text
            } else {
                print!("Parse error - Unexpected string at {row}:{col}:{file}: ");
                if let Some(text) = text.get(..10) {
                    print!("{text}...");
                } else {
                    print!("{text}");
                }
                println!();
                exit(1);
            }
        };
    }
    return tokens;
}

const KEYWORDS: [&'static str; 22] = [
    "+", "-", "*", "/", // Math
    "==", "!=", ">", "<", ">=", "<=", // Conditions
    "end", "if", "else", "while", "do", "return", // Control Flow
    "dump", // Debug
    "proc",
    "var", "let", // Variables
    "^", "!" // Memory
];

const PUNCTUATION: [&'static str; 2] = [
    ";", // Var Dec
    "@" // Variables
];

fn parse_comment_block<'a>(text: &'a str, row: &mut usize, col: &mut usize) -> Option<&'a str> {
    let Some(mut text) = text.strip_prefix("/*") else {
        return None;
    };
    *col += 2;
    while !text.is_empty() {
        if text.starts_with("*/") {
            *col += 2;
            text = &text[2..];
            break;
        } else if text.starts_with('\n') {
            *row += 1;
            *col = 1;
            text = &text[1..];
        } else {
            *col += 1;
            text = &text[1..];
        }
    }
    Some(text)
}

fn parse_comment<'a>(text: &'a str, row: &mut usize, col: &mut usize) -> Option<&'a str> {
    let Some(text) = text.strip_prefix("//") else {
        return None;
    };
    *col += 2;
    let mut i = 0;
    for ch in text.chars() {
        if ch == '\n' {
            break;
        }
        i += 1;
        if ch == '\n' {
            *row += 1;
            *col = 1;
        } else {
            *col += 1;
        }
    }
    Some(
        if i == text.len() {
            ""
        } else {
            &text[i..]
        },
    )
}

fn parse_whitespace<'a>(text: &'a str, row: &mut usize, col: &mut usize) -> Option<&'a str> {
    let mut i = 0;
    for ch in text.chars() {
        if !ch.is_whitespace() {
            break;
        }
        i += 1;
        if ch == '\n' {
            *row += 1;
            *col = 1;
        } else {
            *col += 1;
        }
        
    }
    if i == 0 {
        return None;
    }
    Some(
        if i == text.len() {
            ""
        } else {
            &text[i..]
        },
    )
}

fn parse_keyword_or_identifier<'a>(text: &'a str, col: &mut usize) -> Option<(&'a str, &'a str)> {
    if let None = text.strip_prefix(is_identifier_start) {
        return None;
    }
    let mut i = 0;
    for ch in text.chars() {
        if !is_identifier_continue(ch) {
            break;
        }
        i += 1;
        *col += 1;
    }
    if i == 0 {
        return None;
    }
    Some((
        if i == text.len() {
            ""
        } else {
            &text[i..]
        },
        &text[..i]
    ))
}

fn parse_punctuation<'a>(text: &'a str, col: &mut usize)  -> Option<(&'a str, &'static str)> {
    for st in PUNCTUATION {
        if let Some(text) = text.strip_prefix(st) {
            *col += st.len();
            return Some((text, st));
        }
    }
    return None;
}

fn parse_number_literal<'a>(text: &'a str, col: &mut usize) -> Option<(&'a str, &'a str)> {
    let mut i = 0;
    for ch in text.chars() {
        if !ch.is_digit(10) {
            break;
        }
        i += 1;
        *col += 1;
    }
    if i == 0 {
        return None;
    }
    Some((
        if i == text.len() {
            ""
        } else {
            &text[i..]
        },
        &text[..i]
    ))
}

fn parse_string_literal<'a>(text: &'a str, row: &mut usize, col: &mut usize, file: &str) -> Option<(&'a str, &'a str)> {
    let Some(text) = text.strip_prefix('"') else {
        return None;
    };
    let (start_row, start_col) = (*row, *col);
    *col += 1;
    let mut i = 0; 
    for ch in text.chars() {
        i += 1;
        if ch == '\n' {
            *row += 1;
            *col = 1;
        } else {
            *col += 1;
        }
        if ch == '"' {
            break;
        }
    }
    if i == text.len() {
        println!("Parse error: String literal not ended by a \" at {start_row}:{start_col}:{file}");
        exit(1);
    }
    i += 1;
    Some((
        if i == text.len() {
            ""
        } else {
            &text[i..]
        },
        &text[0..i - 1]
    ))
}

fn into_keyword(word: &str) -> Option<&'static str> {
    for st in KEYWORDS {
        if word == st {
            return Some(st);
        }
    }
    return None;
}

fn is_identifier_start(ch: char) -> bool {
    !ch.is_whitespace() && !ch.is_digit(10)
//    ch.is_alphabetic() || ch == '_'
}

fn is_identifier_continue(ch: char) -> bool {
    !ch.is_whitespace()
// ch.is_alphanumeric() || ch == '_'
}
