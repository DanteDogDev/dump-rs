use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        eprintln!("No Arguments Passed >:(");
        process::exit(1);
    }
    let filenames = args.iter().skip(1);
    for string in filenames {
        parse_binary(string);
    }
}

fn parse_binary(filename: &str) {
    println!("Parsing Binary Of File {}\n", filename);

    let source = fs::read(filename)
        .unwrap_or_else(|_| panic!("Error Reading File {}", filename));

    let mut offset = 0;
    loop {
        let iter = source.iter().skip(offset).take(8);

        for byte in iter.clone() {
            print!("{byte:02X} ");
            offset += 1;
        }
        let fill = offset % 8;
        if fill != 0 {
            for _i in 1..=(8 - fill) {
                print!("   ");
            }
        }
        print!("\t");
        for byte in iter {
            if !char::is_ascii_graphic(&(*byte as char)) && *byte as char != ' ' {
                print!("\x1b[32m.\x1b[0m");
                continue;
            }
            print!("{}", *byte as char);
        }
        println!();
        if offset == source.len() {
            break;
        }
    }
}
