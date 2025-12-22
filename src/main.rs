use std::{env, fs, process};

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
    let source = fs::read_to_string(filename)
        .expect(format!("Error Reading File {}", filename).as_str());

    let source = source.into_bytes();

    let mut offset = 0;
    loop {
        let iter = source.iter().skip(offset).take(8);
        for byte in iter.clone() {
            print!("{:02X} ", byte);
            offset += 1;
        }
        if (offset % 8) != 0 {
            for _i in 1..(9 - offset % 8) {
                print!("   ");
            }
        }
        print!("\t");
        for byte in iter.clone() {
            if !char::is_ascii_graphic(&(*byte as char)) && *byte as char != ' ' {
                print!("{}.{}", "\x1b[32m", "\x1b[0m");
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
