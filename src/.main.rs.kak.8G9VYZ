use lexer::*;
use compiler::*;
use interpretor::*;
use std::{
    env::*,
    fs::*,
    process::*,
};

mod lexer;
mod compiler;
mod interpretor;
mod x86_64;

#[derive(Debug)]
pub struct Token<'a> {
    string: &'a str,
    row: usize,
    col: usize,
    file: &'a str,
    token_type: TokenType,
}

#[derive(Debug, Eq, PartialEq)]
pub enum TokenType {
    Keyword,
    Identifier,
    Punctuation,
    NumberLiteral,
    StringLiteral
}

#[derive(Debug, Eq, PartialEq)]
pub enum Op {
    AddS32, SubS32, MultS32, DivS32, // Math
    Eq, NotEq, Ls, Gr, LsOrEq, GrOrEq, // Conditions
    Label(String),
    Push([u8; 4]),
    PushPtr(usize),
    Goto(String),
    CondGoto(String),
    MoveToTop {
        pos: usize,
        size: usize,
    },
    Write32,
    Deref32,
    Return, Call, // Functions
    MoveStackPtr(isize),
}

fn main() {
    let Some(file) = args().skip(1).next() else {
        println!("Error: No filepath provided");
        exit(1);
    };
    let contents = read_to_string(&file).unwrap_or_else(|err| {
        println!("Error: File could not be read - {err}");
        exit(1);
    });

    let tokens = lex(&contents, &file);

    println!("### Tokens: ");
    for token in &tokens {
        println!("{:?}", *token);
    }
    println!();

    let ops = parse(tokens);

    println!("### Bytecode: ");
    for op in &ops {
        println!("{:?}", *op);
    }
    println!();

    interpret(ops);
}
