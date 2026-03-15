#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(unused_imports)]
#![allow(unused_variables)]

pub mod parsing;
pub mod scanner;

use std::fs::{self};
// use std::path::{PathBuf};

// use parsing::test_expression;
use parsing::Parser;
use scanner::{Scanner, Token, TokenType};
use std::env;

pub fn handle_cmd_error(size: usize) {
    eprintln!("Error: {size} arguments passed instead of a maximum of 1");
}

pub fn syntax_error(line: usize, position: usize, message: String) {
    todo!()
}

fn main() {
    let arg = env::args().skip(1).collect::<Vec<_>>();
    if arg.len() > 1 {
        handle_cmd_error(arg.len());
    } else if arg.len() == 0 {
        println!("kain-live %>");
    } else {
        match fs::read_to_string(arg[0].clone()) {
            Ok(file) => {
                // println!("{file:?}");
                let mut scan = Scanner::new(file);
                // println!("{:#?}", &scan);
                scan.scan_char();
                println!("{}", &scan);

                let mut parser = Parser::new(&scan);

                match parser.parse() {
                    Ok(res) => println!("Parser Expression AST: {res}"),
                    Err(error) => eprintln!("Error occured: {error}"),
                }
            }
            Err(err) => eprintln!("Error: {err}"),
        }
    }

    // let _ = test_expression();
}
