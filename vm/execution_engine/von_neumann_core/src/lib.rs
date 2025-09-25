use memory_system::MemorySystem;
use vm_types::Instruction;

const NUM_REGISTERS: usize = 16;

// Merkle DAG: vm.ExecutionEngine.VonNeumannCore
// Defines the interface for a sequential, Von Neumann-style execution core.
pub trait VonNeumannCore {
    fn run(&mut self, memory: &mut dyn MemorySystem);
}

pub struct VonNeumannCoreImpl {
    registers: [u64; NUM_REGISTERS],
    ip: u64, // Instruction Pointer
}

impl VonNeumannCoreImpl {
    pub fn new() -> Self {
        Self {
            registers: [0; NUM_REGISTERS],
            ip: 0,
        }
    }

    fn fetch(&mut self, memory: &dyn MemorySystem) -> Option<Instruction> {
        // This is a simplification. In a real system, instructions are variable size
        // and would be decoded from a byte stream. Here we assume we can read
        // a whole Instruction enum directly from memory, which isn't realistic but
        // simplifies the simulation.
        // For now, we'll just read from a slice passed to `run`.
        None 
    }
}

impl VonNeumannCore for VonNeumannCoreImpl {
    fn run(&mut self, memory: &mut dyn MemorySystem) {
        // The program is passed directly for now, bypassing a realistic fetch cycle from memory.
        let program = [
            // Example program: Load value 42 from address 0, add 10, store result to address 1
            Instruction::Load { dest_reg: 0, addr: 0 }, // Load from addr 0 (initially 0)
            Instruction::Add { dest_reg: 1, src1_reg: 0, src2_reg: 0 }, // R1 = R0 + R0 = 0
            Instruction::Store { src_reg: 1, addr: 1 }, // Store R1 to addr 1
            Instruction::Load { dest_reg: 2, addr: 1 }, // Load from addr 1 into R2
            Instruction::Add { dest_reg: 3, src1_reg: 2, src2_reg: 2 }, // R3 = R2 + R2
            Instruction::Halt,
        ];

        loop {
            if self.ip as usize >= program.len() {
                println!("Instruction pointer out of bounds.");
                break;
            }

            let instruction = &program[self.ip as usize];
            self.ip += 1;

            match instruction {
                Instruction::Load { dest_reg, addr } => {
                    let val = memory.read(*addr);
                    self.registers[*dest_reg as usize] = val as u64;
                    println!("Loaded value {} from addr {} into R{}", val, addr, dest_reg);
                }
                Instruction::Store { src_reg, addr } => {
                    let val = self.registers[*src_reg as usize] as u8;
                    memory.write(*addr, val);
                     println!("Stored value {} from R{} into addr {}", val, src_reg, addr);
                }
                Instruction::Add { dest_reg, src1_reg, src2_reg } => {
                    let val1 = self.registers[*src1_reg as usize];
                    let val2 = self.registers[*src2_reg as usize];
                    self.registers[*dest_reg as usize] = val1 + val2;
                    println!("R{} = R{} ({}) + R{} ({}) = {}", dest_reg, src1_reg, val1, src2_reg, val2, val1+val2);
                }
                Instruction::Sub { dest_reg, src1_reg, src2_reg } => {
                    let val1 = self.registers[*src1_reg as usize];
                    let val2 = self.registers[*src2_reg as usize];
                    self.registers[*dest_reg as usize] = val1 - val2;
                    println!("R{} = R{} ({}) - R{} ({}) = {}", dest_reg, src1_reg, val1, src2_reg, val2, val1-val2);
                }
                Instruction::Jz { reg, new_ip } => {
                    if self.registers[*reg as usize] == 0 {
                        self.ip = *new_ip;
                        println!("Jumped to {}", new_ip);
                    }
                }
                Instruction::Halt => {
                    println!("Halt instruction encountered.");
                    break;
                }
            }
        }
    }
}
