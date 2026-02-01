use std::env;
use std::fs;
use std::io::Read;
fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{:?}",args[1]);
    let mut file = fs::File::open(args[1].clone()).expect("File not found");

    let mut contents = Vec::new();
    file.read_to_end(&mut contents).expect("Failed to read file");
    for (i,chunk) in contents.chunks(16).enumerate(){
       print!("{:08X}  ",i*16);
       for byte in chunk {
          print!("{:02X} ",byte);
       }
       for _ in 0..(16-chunk.len()) {
           print!("   ");
       }
       for byte in chunk {
           if *byte >= 32 && *byte <= 126 {
              print!("{}",*byte as char);
           } else {
               print!(".");
           }
       }
       println!();
    }
}
