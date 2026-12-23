/*use crate::*;

const STACK_SIZE = 4000000;

struct Stack {
    bytes: Box<&mut [u8; STACK_SIZE]>,
    len: usize,
}

impl Stack {
    fn pop<const N: usize>(&mut self) -> [u8; N] {
        if self.len <= N {
            println!("Runtime error: Stack underflow");
            exit(1);
        }
	self.len -= N;
        return bytes[self.len .. self.len + N].clone()
    }

    fn push<const N: usize>(&mut self; add: [u8; N]) {
        if self.len + N >= STACK_SIZE {
            println!("Runtime error: Stack overflow");
            exit(1);
        }
        for byte in add {
            self.bytes[self.len] = byte;
            self.len += 1;
        }
    }
}

struct Interpretor {
    ops: Vec<Op>,
    curr_op: usize,
    stack: Stack,
}

impl Interpretor {
    fn next() {
        match ops.first() {
            Op::AddS32 => self.binop<i32, std::ops::Add::add>,
            Op::SubS32 => self.binop<i32, std::ops::Sub::sub>,
            Op::MultS32 => self.binop<i32, std::ops::Mult::mult>,
            Op::DivS32 => self.binop<i32, std::ops::Div::div>,
            Op::PushS32(lit) => self.push<i32>(lit),
            Op::PushPtr(lit) => self.push<usize>(lit),
            Op::Goto(lit) => self.curr_op = lit,
            Op::CondGoto(lit) => {
                self.
            }
            Op::MoveStackPtr(lit) => {

            }

        match ops[i] {
            Op::PushS32(lit) => {
                stack.push<4>(lit.to_ne_bytes())
                i += 1;
            }
            Op::PushPtr(lit) => {
                stack.push<size_of::<usize>()>(lit.to_ne_bytes())
                i += 1;
            }
            Op::AddS32 => {
                let fst = i32::from_ne_bytes(stack.pop<4>);
                let scnd = i32::from_ne_bytes(stack.pop<4>);
                stack.push<4>((scnd + fst).to_ne_bytes());
                i += 1;
            }
            Op::SubS32 => {
                let fst = i32::from_ne_bytes(stack.pop<4>);
                let scnd = i32::from_ne_bytes(stack.pop<4>);
                stack.push32((scnd - fst).to_ne_bytes());
                i += 1;
            }
            Op::MultS32 => {
                let fst = i32::from_ne_bytes(stack.pop<4>);
                let scnd = i32::from_ne_bytes(stack.pop<4>);
                stack.push32((scnd * fst).to_ne_bytes());
                i += 1;
            }
            Op::DivS32 => {
                let fst = i32::from_ne_bytes(stack.pop<4>);
                let scnd = i32::from_ne_bytes(stack.pop<4>);
                stack.push32((scnd / fst).to_ne_bytes());
                i += 1;
            }
            Op::EqS32 => {
                let fst = i32::from_ne_bytes(stack.pop32());
                let scnd = i32::from_ne_bytes(stack.pop32());
                stack.push8((fst == sncd) as u8);
                i += 1;
            }
            Op::NotEq => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(if scnd != fst { 1 } else { 0 });
                i += 1;
            }
            Op::Gr => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(if scnd > fst { 1 } else { 0 });
                i += 1;
            }
            Op::Ls => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(if scnd < fst { 1 } else { 0 });
                i += 1;
            }
            Op::GrOrEq => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(if scnd >= fst { 1 } else { 0 });
                i += 1;
            }
            Op::LsOrEq => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(if scnd <= fst { 1 } else { 0 });
                i += 1;
            }
            Op::Goto(adr) => {
    	        i = adr;
            }
            Op::CondGoto(adr) => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                i = if fst != 0 { i + 1 } else { adr }
            }
            Op::Dump => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                println!("{fst}");
                i += 1;
            }
            Op::MoveStackPtr(_) => {
                stack.push(0);
                i += 1;
            }
            Op::MoveToTop{pos, size} => {
                stack.push(stack[stack_frame + pos / 4]);
                i += 1;
            }
            Op::Write32 => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack[stack_frame + (fst / 4) as usize] = scnd;
                i += 1;
            }
            Op::Deref32 => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(stack[(fst / 4) as usize]);
                i += 1;
            }
            Op::Call => {
                stack.push(stack.len());
                stack.push(i + 1);
                i += 1;
            }
            Op::Return => {
                let Some(fst) = stack.pop() else {
                    panic!("Every return should match a call");
                };
                let Some(scnd) = stack.pop() else {
                    panic!("Every return should match a call");
                };
                while (stack.len > scnd) {
                    stack.pop();
                }
                i = fst;
            }
        }
        }
    }

    fn binop<T, F: Fn(T, T) -> T>(&mut self, f: F) {
        const size = size_of::<T>();
        let fst = T::from_ne_bytes(stack.pop<size>);
        let scnd = T::from_ne_bytes(stack.pop<size>);
        stack.push<size>(f(scnd, fst).to_ne_bytes());
        stack.curr_op += 1;
    }
}

pub fn interpret(ops: Vec<Op>) {
    let mut interpretor = Interpretor {
        ops,
        curr_op: 0,
        stack: Stack {
            bytes: Box::new(),
            len = 0,
        }
    };
    while !interpretor.next();
}*/

