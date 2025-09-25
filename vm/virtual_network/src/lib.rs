// Merkle DAG: vm.VirtualNetwork
// Defines the interface for the virtualized network topology.
pub trait VirtualNetwork {
    fn send_packet(&self);
}
pub struct VirtualNetworkImpl;
impl VirtualNetwork for VirtualNetworkImpl {
    fn send_packet(&self) {
        println!("Sending packet.");
    }
}
