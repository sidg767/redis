#![allow(unused_imports)]
use std::{io,net::TcpListener};

fn main() {
 let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

 for stream in listener.incoming() {
     match stream {
         Ok(_stream) => {
             println!("accepted new connection");
         }
         Err(e) => {
             println!("error: {}", e);
         }
     }
 }
let mut rst =String::new();
 io::stdin().read_line(& mut rst).unwrap();
}





