#[cfg(test)]
mod tests {
    use crate::instructions::opcodes::chip8::{combine_u8_to_u16, translate};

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
    fn test_opcode_00e0() {
        let cmd: u32 = 0x00e0;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x0, "cmd test");
        assert_eq!(result.x, 0x0, "x test");
        assert_eq!(result.y, 0xe, "y test");
        assert_eq!(result.n, 0x0, "n test");
        assert_eq!(result.nn, 0xe0, "nn test");
        assert_eq!(result.nnn, 0xe0, "nnn test");
    }

    #[test]
    fn test_opcode_00ee() {
        let cmd: u32 = 0x00ee;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x0, "cmd test");
        assert_eq!(result.x, 0x0, "x test");
        assert_eq!(result.y, 0xe, "y test");
        assert_eq!(result.n, 0xe, "n test");
        assert_eq!(result.nn, 0xee, "nn test");
        assert_eq!(result.nnn, 0xee, "nnn test");
    }

    #[test]
    fn test_opcode_1nnn() {
        let cmd: u32 = 0x1234;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x1, "cmd test");
        assert_eq!(result.x, 0x2, "x test");
        assert_eq!(result.y, 0x3, "y test");
        assert_eq!(result.n, 0x4, "n test");
        assert_eq!(result.nn, 0x34, "nn test");
        assert_eq!(result.nnn, 0x234, "nnn test");
    }

    #[test]
    fn test_opcode_2nnn() {
        let cmd: u32 = 0x2134;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x2, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x3, "y test");
        assert_eq!(result.n, 0x4, "n test");
        assert_eq!(result.nn, 0x34, "nn test");
        assert_eq!(result.nnn, 0x134, "nnn test");
    }

    #[test]
    fn test_opcode_3nnn() {
        let cmd: u32 = 0x3124;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x3, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x4, "n test");
        assert_eq!(result.nn, 0x24, "nn test");
        assert_eq!(result.nnn, 0x124, "nnn test");
    }
    #[test]
    fn test_opcode_4nnn() {
        let cmd: u32 = 0x4123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x4, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_5nnn() {
        let cmd: u32 = 0x5123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x5, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_6nnn() {
        let cmd: u32 = 0x6123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x6, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_7nnn() {
        let cmd: u32 = 0x7123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x7, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_8nnn() {
        let cmd: u32 = 0x8123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x8, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_9nnn() {
        let cmd: u32 = 0x9123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x9, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_annn() {
        let cmd: u32 = 0xa123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xa, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_bnnn() {
        let cmd: u32 = 0xb123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xb, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_cnnn() {
        let cmd: u32 = 0xc123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xc, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_dnnn() {
        let cmd: u32 = 0xd123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xd, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_ennn() {
        let cmd: u32 = 0xe123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xe, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_fnnn() {
        let cmd: u32 = 0xf123;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xf, "cmd test");
        assert_eq!(result.x, 0x1, "x test");
        assert_eq!(result.y, 0x2, "y test");
        assert_eq!(result.n, 0x3, "n test");
        assert_eq!(result.nn, 0x23, "nn test");
        assert_eq!(result.nnn, 0x123, "nnn test");
    }
    #[test]
    fn test_opcode_0000() {
        let cmd: u32 = 0x0000;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0x0, "cmd test");
        assert_eq!(result.x, 0x0, "x test");
        assert_eq!(result.y, 0x0, "y test");
        assert_eq!(result.n, 0x0, "n test");
        assert_eq!(result.nn, 0x00, "nn test");
        assert_eq!(result.nnn, 0x000, "nnn test");
    }
    #[test]
    fn test_opcode_ffff() {
        let cmd: u32 = 0xffff;
        let result = translate(&cmd);

        assert_eq!(result.cmd, 0xf, "cmd test");
        assert_eq!(result.x, 0xf, "x test");
        assert_eq!(result.y, 0xf, "y test");
        assert_eq!(result.n, 0xf, "n test");
        assert_eq!(result.nn, 0xff, "nn test");
        assert_eq!(result.nnn, 0xfff, "nnn test");
    }
}
