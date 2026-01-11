fn main() {
    let args = std::env::args().collect::<Vec<String>>();

    if args.len() != 2 {
        println!("Usage: rasic <script>");
        println!("Where <script> is a relative path to a .ras script to run.");
        return;
    }

    let contents = read_file(&args[1]);
    //interpret(contents);
    print!("{contents}");
}

fn interpret(source: String) {
    todo!();
}
fn read_file(path: &String) -> String {
    return std::fs::read_to_string(path).expect("Cannot read the file");
}