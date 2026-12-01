pub mod chip8 {
    #[derive(Debug)]
    pub struct instruction_data {
        pub cmd: u8,
        pub x: u8,
        pub y: u8,
        pub n: u8,
        pub nn: u16,
        pub nnn: u32,
    }

    pub fn translate(instruction: &u32) -> instruction_data {
        // converting using `as u8` should be fine here since I made sure that the 8 relevant bits are at the correct positions
        let cmd: u8 = (((instruction >> 8) & 0b1111_0000) >> 4) as u8;
        let x: u8 = ((instruction >> 8) & 0b0000_1111) as u8;
        let y: u8 = ((instruction & 0b1111_0000) >> 4) as u8;
        let n: u8 = (instruction & 0b0000_1111) as u8;

        // converting using `as u16` should be fine here since I made sure that the 16 relevant bits are at the correct positions
        let nn: u16 = (instruction & 0b0000_0000_1111_1111) as u16;
        let nnn: u32 = instruction & 0b0000_1111_1111_1111;

        instruction_data {
            cmd: cmd,
            x: x,
            y: y,
            n: n,
            nn: nn,
            nnn: nnn,
        }
    }

    pub fn combine_u8_to_u16(a: u8, b: u8) -> u16 {
        (a as u16) * (256) + (b as u16)
    }
}
