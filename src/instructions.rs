#[derive(Debug)]
struct InstructionData {
    cmd: u8,
    x: u8,
    y: u8,
    n: u8,
    nn: u16,
    nnn: u32,
}

fn translate(instruction: &u32) -> InstructionData {
    let cmd: u8 = (instruction << 24);
    let x: u8 = (instruction << 16);
    let y: u8 = (instruction << 8);
    let n: u8 = (instruction << 24);
    let nn: u8 = (instruction << 24);
    let nnn: u8 = (instruction << 24);

    InstructionData {
        cmd: cmd,
        x: x,
        y: y,
        n: n,
        nn: nn,
        nnn: nnn,
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn translateTest1() {
        let result = translate(0xffff);
        println!("{:?}", result);
    }
}
