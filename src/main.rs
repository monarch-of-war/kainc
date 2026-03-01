pub mod scanner;
pub mod parsing;

use std::fs::{self, File};
use std::path::{PathBuf};
use std::env;
use scanner::Scanner;


pub fn handle_cmd_error(size: usize){
    eprintln!("Error: {size} arguments passed instead of a maximum of 1");
}

pub fn syntax_error(line: usize, position: usize, message: String){
    todo!()
}

fn main() {
    let arg = env::args().skip(1).collect::<Vec<_>>();
    if arg.len() > 1{
        handle_cmd_error(arg.len());
    }else if arg.len() == 0{
        println!("kain-live %>");
    }else{
        match fs::read_to_string(arg[0].clone()) {
            Ok(file) => {
                // println!("{file:?}");
                let mut scan = Scanner::new(file);
                // println!("{:#?}", &scan);
                scan.scan_char();
                println!("{:#?}", scan);
            },
            Err(err) => eprintln!("Error: {err}"),
        }
    }
}
