use std::fs::*;
use std::io::prelude::*;

fn generate(ops: Vec<Op>, file_path: String) {
    let mut buffer = File::create(file_path).unwrap_or_else(|err| {
        println!("Erorr: Could not open file - {err}");
        exit(1)jj;
    }
    write!( buffer,
"global _start

section .text
_start:"
    );
    for op in ops {
        match op {
            Op::AddS32 => write!(buffer,
"pop rax
pop rbx
add rax, rbx
push rax"),
            Op::SubS32 => write!(buffer,
"pop rax
pop rbx
sub rax, rbx
push rax"),
            Op::MulS32 => write!(buffer,
"pop rax
pop rbx
mul rax, rbx
push rax"),
            Op::DivS32 => write!(buffer,
"pop rax
pop rbx
div rax, rbx
push rax"),
	    Op::PushS32(lit) => write!(buffer,
"push {lit}"),
            Op::PushPtr(lit) => write!(buffer,
"push {lit}"),
            Op::Goto(label) => write!(buffer,
"jmp {label}"),
	    Op::Call(label) => write!(buffer,
"call {label}"),
	    Op::EqS32(label) => write!(buffer,
"pop rax
pop rbx
cmp rax, rbx
sete al
movzx rax, al
push rax"),
        }
    }
}
