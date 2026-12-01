use crate::*;

pub fn parse<'a>(tokens: Vec<Token<'a>>) -> Vec<Op> {
    let mut parser = Parser {
        tokens: &tokens,
        ops: Vec::new(),
        vars: Vec::new(),
        stack_size: 0,
    };
    while !parser.tokens.is_empty() {
        parser.parse_one();
    }
    return parser.ops.into_iter().map(|op| {
        op.expect("All operations should be known after parsing")
    }).collect();
}

struct Parser<'a> {
    tokens: &'a[Token<'a>],
    ops: Vec<Option<Op>>,
    vars: Vec<Var<'a>>,
    stack_size: usize,
}

struct Var<'a> {
    name: &'a str,
    pos: usize,
    size: usize,
}

impl<'a> Parser<'a> {
    fn parse_one(&mut self) {
        if self.parse_primitive() {
            return;
        }
        if self.parse_push() {
            return;
        }
        if self.parse_if() {
            return;
        }
        if self.parse_while() {
            return;
        }
        println!("Parse error");
        exit(1);
    }

    fn parse_primitive(&mut self) -> bool {
        if self.parse_keyword("dump") {
            self.ops.push(Some(Op::Dump));
            return true;
        }
        if self.parse_keyword("+") {
            self.ops.push(Some(Op::Add));
            return true;
        }
        if self.parse_keyword("-") {
            self.ops.push(Some(Op::Sub));
            return true;
        }
        if self.parse_keyword("*") {
            self.ops.push(Some(Op::Mult));
            return true;
        }
        if self.parse_keyword("/") {
            self.ops.push(Some(Op::Div));
            return true;
        }
        if self.parse_keyword("==") {
            self.ops.push(Some(Op::Eq));
            return true;
        }
        if self.parse_keyword("!=") {
            self.ops.push(Some(Op::NotEq));
            return true;
        }
        if self.parse_keyword(">") {
            self.ops.push(Some(Op::Gr));
            return true;
        }
        if self.parse_keyword("<") {
            self.ops.push(Some(Op::Ls));
            return true;
        }
        if self.parse_keyword(">=") {
            self.ops.push(Some(Op::GrOrEq));
            return true;
        }
        if self.parse_keyword("<=") {
            self.ops.push(Some(Op::LsOrEq));
            return true;
        }
        return false;
    }

    fn parse_push(&mut self) -> bool {
        let token = self.tokens.first().expect("Should not try to parse if no tokens remaining");
        if token.token_type != TokenType::NumberLiteral {
            return false;
        }
        let num = token.string.parse().expect("Number literal token should contain valid number");
        self.tokens = &self.tokens[1..];
        self.ops.push(Some(Op::PushS32(num)));
        return true;
    }

    fn parse_if(&mut self) -> bool {
        if !self.parse_keyword("if") {
            return false;
        }

        let if_addr = self.ops.len();
        self.ops.push(None);
        self.parse_until("end");

	if !self.parse_keyword("else") {
            self.ops[if_addr] = Some(Op::CondGoto(self.ops.len()));
            return true;
	}

	self.ops[if_addr] = Some(Op::CondGoto(self.ops.len() + 1));
        let else_addr = self.ops.len();
        self.ops.push(None);

	if !self.parse_if() {
            self.parse_until("end");
	}

        self.ops[else_addr] = Some(Op::Goto(self.ops.len()));
        return true;
    }

    fn parse_while(&mut self) -> bool {
	if !self.parse_keyword("while") {
            return false;
	}
	let while_adr = self.ops.len();
	self.parse_until("do");
	let do_adr = self.ops.len();
	self.ops.push(None);
	self.parse_until("end");
	self.ops.push(Some(Op::Goto(while_adr)));
	self.ops[do_adr] = Some(Op::CondGoto(self.ops.len()));
	return true;
    }

    fn parse_let_dec(&mut self) -> bool {
        if !self.parse_keyword("let") {
            return false;
        }
        let Some(identifier) = self.parse_identifier() else {
            println!("Expected identifier in let binding");
            exit(1);
        };
        for var in &self.vars {
            if *var.name == *identifier {
                println!("Aleady used identifier in let binding");
                exit(1);
            }
        }
        self.vars.push(Var {
            name: identifier,
            pos: self.stack_size - 4,
            size: 4,
        });
        return true;
    }

    fn parse_var(&mut self) -> bool {
       	let Some(identifier) = self.parse_identifier() else {
           return false;
       	};
       	let mut i = 0;
       	while i < self.vars.len() {
           if self.vars[i].name == identifier {
               break;
           }
       	}
       	if i == self.vars.len() {
           println!("Use of undeclared identifier");
           exit(1);
       	}
       	self.ops.push(Some(Op::MoveToTop{
           pos: self.vars[i].pos,
           size: self.vars[i].size,
       	}));
       	return true;
    }

    fn parse_var_dec(&mut self) -> bool {
        if !self.parse_keyword("var") {
            return false;
        }
        let Some(identifier) = self.parse_identifier() else {
            println!("Expected identifier in var declaration");
            exit(1);
        };
        for var in &self.vars {
            if var.name == identifier {
                println!("Aleady used identifier in var declaration");
                exit(1);
            }
        }
        self.vars.push(Var {
            name: identifier,
            pos: self.stack_size,
            size: 4,
        });
        self.stack_size += 4;
        self.ops.push(Some(Op::MoveStackPtr(4)));
        return true;
    }

    fn parse_identifier(&mut self) -> Option<&str> {
        let Some(token) = self.tokens.first() else {
            return None;
        };
        if token.token_type != TokenType::Identifier {
            return None;
        }
        return Some(token.string);
    }

    fn parse_proc(&mut self) -> bool {
        unimplemented!();
//        if !self.parse_keyword("proc") {
//            return false;
//        }
//        let Some(identifier) = self.parse_identifier else {
//            println!("Expected identifier in procdec");
//            exit(1);
//        }
//        loop {
//            let Some(identifier) = self.parse_identifier else {
//                println!("Expected identifier in vardec");
//                exit(1);
//            }
//            vars.push(Var {
//                name: identifier,
//                pos: stack_size,
//                size: 4,
//            });
//            stack_size += 4;
//            if !self.parse_keyword(";") {
//                return true;
//            }
//         }
//        let i = self.ops.len();
//
//        self.ops.push(Op::NoOp);
//        self.parse_until("end");
//        self.ops[i] = Op::GoTo(self.ops.len());
    }

    fn parse_until(&mut self, word: &str) {
        while !self.tokens.is_empty() {
            if self.parse_keyword(word) {
                return;
            }
            self.parse_one();
        }
        println!("Parse error: Missing delimiter, expected {word}");
        exit(1);
    }

    fn parse_keyword(&mut self, word: &str) -> bool {
        let Some(token) = self.tokens.first() else {
            return false;
        };
        if token.token_type != TokenType::Keyword {
            return false;
        }
        if token.string != word {
            return false;
        }
        self.tokens = &self.tokens[1..];
        return true;
    }
}

