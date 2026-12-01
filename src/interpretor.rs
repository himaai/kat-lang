use crate::*;

pub fn interpret(ops: Vec<Op>) {
    let mut stack: Vec<i32> = Vec::new();
    let mut i = 0;
    while i < ops.len() {
        match ops[i] {
            Op::PushS32(lit) => {
                stack.push(lit);
                i += 1;
            }
            Op::Add => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(scnd + fst);
                i += 1;
            }
            Op::Sub => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(scnd - fst);
                i += 1;
            }
            Op::Mult => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(scnd * fst);
                i += 1;
            }
            Op::Div => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(scnd / fst);
                i += 1;
            }
            Op::Eq => {
                let Some(fst) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                let Some(scnd) = stack.pop() else {
                    println!("Runtime Error: Stack underflow");
                    exit(1);
                };
                stack.push(if scnd == fst { 1 } else { 0 });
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
                stack.push(stack[pos / 4]);
                i += 1;
            }
        }
    }
}
