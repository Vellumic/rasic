fn main() {
    let args = std::env::args().collect::<Vec<String>>();

    if args.len() != 2 {
        println!("Usage: rasic <script>");
        println!("Where <script> is a relative path to a .ras script to run.");
        return;
    }

    let contents = read_file(&args[1]);

    let rasic = Rasic::new();
    rasic.interpret(contents);
}

fn tokenize(source: String) -> Vec<Token> {
    todo!();
}

enum TokenType {
    WORD, NUMBER, STRING, LABEL, LINE,
    EQUALS, OPERATOR, LEFT_PAREN, RIGHT_PAREN, EOF
}

struct Token {
    text: String,
    r#type: TokenType
}

impl Rasic {
    fn new() -> Self {
        return Self {
            variables: std::collections::HashMap::<String, ()>::new(),
            labels: std::collections::HashMap::<String, i32>::new(),
        };
    }

    fn interpret(&self, source: String) {
        let tokens = tokenize(source);

        let parser = todo!("Parser::new(tokens)");
        let statements: Vec<String> = todo!("parser.parse(self.labels)");

        for current_statement in 0..statements.len() {
            todo!("statements[current_statement].execute();")
        }
    }
}

struct Rasic {
    variables: std::collections::HashMap<String, (/*Value*/)>,
    labels: std::collections::HashMap<String, i32>
}

fn read_file(path: &String) -> String {
    return std::fs::read_to_string(path).expect("Cannot read the file");
}