use crate::*;

pub fn parse<'a>(tokens: Vec<Token<'a>>) -> Vec<Op> {
    let mut parser = Parser {
        tokens: &tokens,
        ops: Vec::new(),
        vars: Vec::new(),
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
    procs: Vec<Proc<'a>>,
    stack_frame: usize,
    global: bool,
}


#[derive(Debug)]
struct Var<'a> {
    name: &'a str,
    pos: usize,
    size: usize,
}

struct Proc<'a> {
    name: &'a str,
    ptr: usize,
}

impl<'a> Parser<'a> {
    fn parse_one(&mut self) {
        if self.parse_primitive()
            || self.parse_push()
            || self.parse_if()
            || self.parse_while()
            || self.parse_address()
            || self.parse_var()
            || self.parse_var_dec()
            || self.parse_let_dec()
        {
            return;
        }

        println!("Parse error");
        exit(1);
    }

    fn parse_address(&mut self) -> bool {
        if !self.parse_punctuation("@") {
            return false;
        }
        let Some(identifier) = self.parse_identifier() else {
            println!("Address of operator not followed by an indentifier");
            exit(1);
        };
       	let mut i = 0;
       	while i < self.vars.len() {
           if self.vars[i].name == identifier {
               break;
           }
           i += 1;
       	}
       	if i == self.vars.len() {
           println!("Use of undeclared identifier, maybe you meant {:?}", self.vars);
           exit(1);
       	}
       	self.ops.push(Some(Op::PushPtr(self.vars[i].pos)));
       	return true;
    }


    fn parse_primitive(&mut self) -> bool {
        let add = Some(
            if self.parse_keyword("dump") {
                self.stack_frame -= 4;
                Op::Dump
            } else if self.parse_keyword("+") {
                self.stack_frame -= 4;
                Op::Add
            } else if self.parse_keyword("-") {
                self.stack_frame -= 4;
                Op::Sub
            } else if self.parse_keyword("*") {
                self.stack_frame -= 4;
                Op::Mult
            } else if self.parse_keyword("/") {
                self.stack_frame -= 4;
                Op::Div
            } else if self.parse_keyword("==") {
                self.stack_frame -= 4;
                Op::Eq
            } else if self.parse_keyword("!=") {
                self.stack_frame -= 4;
                Op::NotEq
            } else if self.parse_keyword(">") {
                self.stack_frame -= 4;
                Op::Gr
            } else if self.parse_keyword("<") {
                self.stack_frame -= 4;
                Op::Ls
            } else if self.parse_keyword(">=") {
                self.stack_frame -= 4;
                Op::GrOrEq
            } else if self.parse_keyword("<=") {
                self.stack_frame -= 4;
                Op::LsOrEq
            } else if self.parse_keyword("!") {
                self.stack_frame -= 8;
                Op::Write32
            } else if self.parse_keyword("^") {
                self.stack_frame -= 4;
                Op::Write32
            } else {
                return false;
            }
        );
        self.ops.push(add);
        return true;
    }

    fn parse_push(&mut self) -> bool {
        let token = self.tokens.first().expect("Should not try to parse if no tokens remaining");
        if token.token_type != TokenType::NumberLiteral {
            return false;
        }
        let num = token.string.parse().expect("Number literal token should contain valid number");
        self.tokens = &self.tokens[1..];
        self.ops.push(Some(Op::PushS32(num)));
        self.stack_frame += 4;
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
	self.stack_frame -= 4;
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
        if name_exists(identifier) {
            println!("Name already used in let dec");
            exit(1);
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
           i += 1;
       	}
       	if i == self.vars.len() {
           println!("Use of undeclared identifier");
           exit(1);
       	}
       	self.ops.push(Some(Op::MoveToTop {
           pos: self.vars[i].pos,
           size: self.vars[i].size,
       	}));
       	self.ops.stack_frame += 4;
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
        if name_exists(identifier) {
            println!("Aleady used identifier in var declaration");
            exit(1);
        }
        self.vars.push(Var {
            name: identifier,
            pos: self.stack_frame,
            size: 4,
        });
        self.ops.push(Some(Op::MoveStackPtr(4)));
        self.ops.stack_frame += 4;
        return true;
    }

    fn parse_proc(&mut self) -> bool {
        if !self.parse_keyword("proc") {
            return false;
        }
        if self.global {
            println!("Procdec only allowed in global scope");
            exit(1);
        }
        let Some(identifier) = self.parse_identifier else {
            println!("Expected identifier in procdec");
            exit(1);
        };
        if name_exists(identifier) {
            println!("Already used name in procdec");
            exit(1);
        }

        self.global = false;
        let proc_start = self.ops.len();
        self.ops.push(None);
        self.procs.push(Proc {
            name: identifier,
            ptr: self.ops.len(),
        });

        if self.parse_punctuation("--") {
            loop {
                let Some(identifier) = self.parse_identifier() else {
                    println!("Expected identifier in procdec varlist");
                    exit(1);
                };
                self.varlist.push(Var {
                    name: identifier,
                    pos: self.stack_frame,
                    size: 4,
                });
                self.stack_frame += 4;
                if self.parse_punctuation(";") {
                    break;
                }
            }
        }

        self.parse_until("end");
        self.ops[proc_start] = Some(Op::Goto(self.ops.len()));
        self.global = true;
        self.ops.push(Some(Op::Return));
        self.stack_frame = 0;
        return true;
    }

    fn parse_until_keyword(&mut self, keyword: &str) {
        while !self.tokens.is_empty() {
            if self.parse_keyword(keyword) {
                return;
            }
            self.parse_one();
        }
        println!("Parse error: Missing delimiter, expected {word}");
        exit(1);
    }

    fn name_exists(&self, name: &str) -> bool {
        for var in &self.vars {
            if *var.name == *name {
                return true;
            }
        }
        for proc in &self.procs {
            if *proc.name == *name {
                return true;
            }
        }
        return false;
    }

    fn parse_identifier(&mut self) -> Option<&'a str> {
        let Some(token) = self.tokens.first() else {
            return None;
        };
        if token.token_type != TokenType::Identifier {
            return None;
        }
        self.tokens = &self.tokens[1..];
        return Some(token.string);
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

    fn parse_punctuation(&mut self, string: &str) -> bool {
        let Some(token) = self.tokens.first() else {
            return false;
        };
        if token.token_type != TokenType::Punctuation
            || token.string != string {
            return false;
        };
        self.tokens = &self.tokens[1..];
        return true;
    }
}
