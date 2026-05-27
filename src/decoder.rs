#[derive(Clone)]
pub struct DecodedInst {
    pub inst: u32,
    pub format_type: String,
    pub details: String,
    pub combinatorial_space: String,
    pub data_limits: String,
    pub binary_str: String,
}

pub fn decode(inst: u32) -> DecodedInst {
    let opcode = inst & 0x7F;
    let bin_str = format!("{:032b}", inst);
    
    let (fmt, det, space, limits) = match opcode {
        0x33 => (
            "R-Type", 
            "Register-to-Register Arithmetic", 
            "Space: 2^5 (rs1) x 2^5 (rs2) x 2^5 (rd)",
            "Data Limit: Operates on full 32-bit registers. No immediate values."
        ),
        0x13 => (
            "I-Type", 
            "Immediate Arithmetic / Load", 
            "Space: 2^5 (rs1) x 2^5 (rd) x 2^12 (imm)",
            "Data Limit (12-bit imm): Unsigned [0 to 4,095] | Signed [-2,048 to +2,047]"
        ),
        0x23 => (
            "S-Type", 
            "Store Operations", 
            "Space: 2^5 (rs1) x 2^5 (rs2) x 2^12 (imm)",
            "Data Limit (12-bit imm): Unsigned [0 to 4,095] | Signed [-2,048 to +2,047]"
        ),
        0x63 => (
            "B-Type", 
            "Conditional Branches", 
            "Space: 2^5 (rs1) x 2^5 (rs2) x 2^12 (imm)",
            "Data Limit (12-bit imm): Branch offset ranges from -4,096 to +4,094 (multiples of 2)"
        ),
        0x6F => (
            "J-Type", 
            "Unconditional Jump", 
            "Space: 2^5 (rd) x 2^20 (imm)",
            "Data Limit (20-bit imm): Unsigned [0 to 1,048,575] | Signed [-524,288 to +524,287]"
        ),
        _ => (
            "Unknown", 
            "Invalid Instruction", 
            "Combinatorial Filter: Sequence discarded",
            "N/A"
        ),
    };

    DecodedInst {
        inst,
        format_type: fmt.to_string(),
        details: det.to_string(),
        combinatorial_space: space.to_string(),
        data_limits: limits.to_string(),
        binary_str: bin_str,
    }
}
