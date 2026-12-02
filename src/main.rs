use crate::instructions::opcodes::chip8::translate;

mod instructions;

fn main() {
    let instruction_1 = translate(0x00C8);
    let instruction_2 = translate(0x0064);

    let output = instruction_1.nn + instruction_2.nn;
    println!("Normal add: {}", output);

    let wrapping_output = instruction_1.nn.wrapping_add(instruction_2.nn);
    println!("Wrapping add: {}", wrapping_output);

    let checked_output = instruction_1.nn.checked_add(instruction_2.nn);
    println!("Checked add: {:?}", checked_output);

    let overflowing_output = instruction_1.nn.overflowing_add(instruction_2.nn);
    println!("Overflowing add: {:?}", overflowing_output);
}
