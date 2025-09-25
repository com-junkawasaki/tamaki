use vm_types::{Instruction, Dag, Packet, IoRequest};

pub trait VonNeumannCore {
    fn fetch_decode_execute(&self, program: &[Instruction]);
}
pub struct VonNeumannCoreImpl;
impl VonNeumannCore for VonNeumannCoreImpl {
    fn fetch_decode_execute(&self, _program: &[Instruction]) {
    }
}

pub trait DataflowRuntime {
    fn schedule_dag(&self, dag: &Dag);
}
pub struct DataflowRuntimeImpl;
impl DataflowRuntime for DataflowRuntimeImpl {
    fn schedule_dag(&self, _dag: &Dag) {
        println!("Scheduling DAG.");
    }
}

pub trait VirtualNetwork {
    fn send_packet(&self, packet: &Packet);
}
pub struct VirtualNetworkImpl;
impl VirtualNetwork for VirtualNetworkImpl {
    fn send_packet(&self, _packet: &Packet) {
        println!("Sending packet.");
    }
}

pub trait IoInterface {
    fn handle_io_request(&self, request: &IoRequest);
}
pub struct IoInterfaceImpl;
impl IoInterface for IoInterfaceImpl {
    fn handle_io_request(&self, _request: &IoRequest) {
        println!("Handling I/O request.");
    }
}
