use std::net::IpAddr;


pub type ClientId = u64;


// A connected tablet.
#[derive(Debug, Clone)]
pub struct Client {
    pub id: ClientId,
    pub address: IpAddr,

    // A short name taken from its browser, such as "iPad".
    pub device: String,
}
