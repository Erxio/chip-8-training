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
    let cmd: u8 = (((instruction >> 8) & 0b1111_0000) >> 4) as u8;
    let x: u8 = ((instruction >> 8) & 0b0000_1111) as u8;
    let y: u8 = ((instruction & 0b1111_0000) >> 4) as u8;
    let n: u8 = (instruction & 0b0000_1111) as u8;
    let nn: u16 = (instruction & 0b0000_0000_1111_1111) as u16;
    let nnn: u32 = (instruction & 0b0000_1111_1111_1111) as u32;

    InstructionData {
        cmd: cmd,
        x: x,
        y: y,
        n: n,
        nn: nn,
        nnn: nnn,
    }
}

fn combine_u8_to_u16(a: u8, b: u8) -> u16 {
    (a as u16) * (256) + (b as u16)
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn translate_test_1() {
        let cmd: u32 = 0xfedc;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xf, "cmd test");
        assert_eq!(result.x, 0xe, "x test");
        assert_eq!(result.y, 0xd, "y test");
        assert_eq!(result.n, 0xc, "n test");
        assert_eq!(result.nn, 0xdc, "nn test");
        assert_eq!(result.nnn, 0xedc, "nnn test");
    }

    #[test]
    fn test_combine_u8_to_u16_1() {
        assert_eq!(combine_u8_to_u16(0x11, 0x22), 0x1122);
    }

    #[test]
    fn test_combine_u8_to_u16_2() {
        assert_eq!(combine_u8_to_u16(0x40, 0x02), 0x4002);
    }

    #[test]
    fn test_combine_u8_to_u16_3() {
        assert_eq!(combine_u8_to_u16(0x05, 0x90), 0x0590);
    }

    #[test]
    fn test_combine_u8_to_u16_4() {
        assert_eq!(combine_u8_to_u16(0x00, 0x00), 0x0000);
    }

    #[test]
    fn test_combine_u8_to_u16_5() {
        assert_eq!(combine_u8_to_u16(0xFF, 0xFF), 0xFFFF);
    }
}

fn main() {}
