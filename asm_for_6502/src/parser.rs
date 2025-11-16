/*
Welcome to my parser for 6502 Assembly files
*/

use std::env; 
// This ties this program to the Environment, letting us get the command line arguments

/* use std::fs;
// This ties the program to the file system */

use std::path::Path;
// This ties the program to a way to verify paths

fn main() {
    let args_result: Vec<String> = env::args().collect(); 
    // Puts the arguments into a Vector of Strings

    let argc = args.len();
    
    if (argc == 2) {
        let args = arg_result;
    } else {
        panic!("Too many arguments found: {}", argc);
    }
    
    let argv_one = Path::new("{}",args[1]);

    if (argv_one.exists() == false) {
        panic!("Path of provided file does not exist: {}", argv_one);
    }

    let file_extension = argv_one.extension();

    let file_ext_info = match file_extension {
        Some(ext) => {
            
        }
    };
    
 
    
    dbg!(args);
}