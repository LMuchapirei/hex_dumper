use std::env;
use std::fs;
use std::io::Read;
fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{:?}",args[1]);
    let mut file = fs::File::open(args[1].clone()).expect("File not found");

    let mut contents = Vec::new();
    file.read_to_end(&mut contents).expect("Failed to read file");
    for byte in &contents {
        print!("{:02X} ",byte);
    }
    println!("");
}
