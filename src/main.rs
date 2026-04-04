use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use redis_starter_rust::de::from_bytes;
use redis_starter_rust::ser::to_bytes;

fn handle_chunk(
    chunk: &Vec<u8>,
    state: &Arc<Mutex<HashMap<String, String>>>,
    mut stream: &TcpStream,
) {
    let commands: Vec<String> = from_bytes(chunk).unwrap();
    let mut cmd_iter = commands.iter();
    match cmd_iter.next().unwrap().to_lowercase().as_str() {
        "ping" => {
            stream.write("+PONG\r\n".as_bytes()).expect("should write");
        }
        "echo" => {
            let out = cmd_iter.next().expect("should have something after echo");
            stream.write(&to_bytes(out).unwrap()).expect("should write");
        }
        "set" => {
            let k = cmd_iter.next().unwrap();
            let v = cmd_iter.next().unwrap();
            state.lock().unwrap().insert(k.clone(), v.clone());
            stream.write("+OK\r\n".as_bytes()).expect("should write");
        }
        "get" => {
            let k = cmd_iter.next().unwrap();
            let v = state.lock().unwrap().get(k).unwrap().clone();
            stream.write(&to_bytes(&v).unwrap()).expect("should write");
        }
        _ => unimplemented!(),
    }
}

fn handle_connection(
    state: Arc<Mutex<HashMap<String, String>>>,
    mut stream: TcpStream,
) -> anyhow::Result<()> {
    // TODO: handle big chunks?
    const CHUNK_SIZE: usize = 256;
    let chunk = &mut [0; CHUNK_SIZE];
    while let Ok(bytes_read) = stream.read(chunk) {
        handle_chunk(&chunk[0..bytes_read].to_vec(), &state, &stream);
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    let app_state = Arc::new(Mutex::new(HashMap::<String, String>::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state = app_state.clone();
                std::thread::spawn(move || handle_connection(state, stream));
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
    Ok(())
}
