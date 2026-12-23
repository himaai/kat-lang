use std::io::prelude::*;
use crate::*;

pub fn generate(ops: Vec<Op>, file_path: &str) {
    let mut buffer = File::create(file_path).unwrap_or_else(|err| {
        println!("Erorr: Could not open file - {err}");
        exit(1);
    });
    writeln!(buffer, "\
global _start

_start:
call main
"
    ).unwrap();
    let mut x = 0;
    let mut iota = || {
        x += 1;
	return x - 1;
    };
    for op in ops {
        match op {
            Op::Add => writeln!(buffer, "\
pop rbx
pop rax
add rax, rbx
push rax"
            ),
            Op::Sub => writeln!(buffer, "\
pop rbx
pop rax
sub rax, rbx
push rax"
            ),
            Op::Mul => writeln!(buffer, "\
pop rbx
pop rax
mul rax, rbx
push rax"),
            Op::Div => writeln!(buffer, "\
pop rbx
pop rax
div rax, rbx
push rax"

            ),
	    Op::Eq => writeln!(buffer, "\
pop rbx
pop rax
cmp rax, rbx
je _{if_true}
push 0
jmp _{end}
_{if_true}:
push 1
_{end}:",
                if_true = iota(),
                end = iota()
	    ),
            Op::NotEq => writeln!(buffer, "\
pop rbx
pop rax
cmp rax, rbx
jne _{if_true}
push 0
jmp _{end}
_{if_true}:
push 1
_{end}:",
                if_true = iota(),
                end = iota()
            ),
            Op::Gr => writeln!(buffer, "\
pop rbx
pop rax
cmp rax, rbx
jg _{if_true}
push 0
jmp _{end}
_{if_true}:
push 1
_{end}:",
                if_true = iota(),
                end = iota()
            ),
            Op::Ls => writeln!(buffer, "\
pop rbx
pop rax
cmp rax, rbx
jl _{if_true}
push 0
jmp _{end}
_{if_true}:
push 1
_{end}:",
                if_true = iota(),
                end = iota()
            ),
            Op::GrOrEq => writeln!(buffer, "\
pop rbx
pop rax
cmp rax, rbx
jge _{if_true}
push 0
jmp _{end}
_{if_true}:
push 1
_{end}:",
                if_true = iota(),
                end = iota()
            ),
            Op::LsOrEq => writeln!(buffer, "\
pop rbx
pop rax
cmp rax, rbx
jle _{if_true}
push 0
jmp _{end}
_{if_true}:
push 1
_{end}:",
                if_true = iota(),
                end = iota()
            ),
            Op::Push(lit) => writeln!(buffer, "\
push {lit}"
            ),
            Op::Label(label) => writeln!(buffer, "\
{label}:"
            ),
            Op::Alloc(_) => writeln!(buffer, "\
sub rsp, 8"
            ),
            Op::Dealloc(_) => writeln!(buffer, "\
add rsp, 8"
            ),
            Op::MoveToTop{pos, size: _} => writeln!(buffer, "\
mov rax, [rbp + {pos}]
push rax"
            ),
            Op::AddrOf(pos) => writeln!(buffer, "\
lea rax, [rbp + {pos}]
push rax"
            ),
            Op::Deref => writeln!(buffer, "\
pop rax
mov rax, [rax]
push rax"
            ),
            Op::Write => writeln!(
                buffer, "\
pop rbx
pop rax
mov [rbx], rax"
            ),
            Op::Goto(label) => writeln!(buffer, "\
jmp {label}"
            ),
            Op::CondGoto(label) => writeln!(buffer, "\
pop rax
cmp rax, 0
je {label}"
            ),
            Op::Call(label) => writeln!(buffer, "\
call {label}"
            ),
            Op::Return => writeln!(buffer, "\
ret"
            ),
            Op::Dump => writeln!(buffer, "\
mov rax, 1
mov rdi, 1
mov rsi, rsp
mov rdx, 8
syscall"
            ),
        }.unwrap();
    }
}
