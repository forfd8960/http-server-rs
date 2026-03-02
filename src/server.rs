pub struct Server {
    pub address: String,
}

impl Server {
    pub fn new(address: String) -> Self {
        Self { address }
    }

    pub fn run(&self) {
        println!("Server is running on {}", self.address);
        // Here you would add the actual server logic to listen for incoming requests
    }
}
