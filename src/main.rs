use crate::instructions::opcodes::chip8::translate;

mod instructions;

fn main() {
    let instruction_1 = translate(0x00C8);
    let instruction_2 = translate(0x0064);

    let output = instruction_1.nn + instruction_2.nn;

    println!("{}", output)
}
