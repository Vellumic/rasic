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
    let mut tokens = Vec::<Token>::new();

    let mut token = String::new();
    let mut state = TokenizeState::DEFAULT;
    
    let char_tokens = "\n=+-*/<>()";
    let token_types = [ TokenType::LINE, TokenType::EQUALS,
        TokenType::OPERATOR, TokenType::OPERATOR, TokenType::OPERATOR,
        TokenType::OPERATOR, TokenType::OPERATOR, TokenType::OPERATOR,
        TokenType::LEFT_PAREN, TokenType::RIGHT_PAREN
    ];

    for c in source.chars() {
        match state {
            TokenizeState::DEFAULT => {
                if char_tokens.contains(c) {
                    tokens.push(Token{text: String::from(c),
                        r#type: token_types[char_tokens.find(c).unwrap()].clone()})
                } else if c.is_alphabetic() {
                    token.push(c);
                    state = TokenizeState::WORD;
                } else if c.is_numeric() {
                    token.push(c);
                    state = TokenizeState::NUMBER;
                } else if c == '"' {
                    state = TokenizeState::STRING;
                } else if c == '\'' {
                    state = TokenizeState::COMMENT;
                }
            }
            TokenizeState::WORD => {
                if c.is_alphanumeric() {
                    token.push(c);
                } else if c == ':' {
                    tokens.push(Token{text: token.clone(), r#type: TokenType::LABEL});
                    token.clear();
                    state = TokenizeState::DEFAULT;
                } else {
                    tokens.push(Token{text: token.clone(), r#type: TokenType::WORD});
                    token.clear();
                    state = TokenizeState::DEFAULT;
                    if char_tokens.contains(c) {
                        tokens.push(Token{text: String::from(c),
                            r#type: token_types[char_tokens.find(c).unwrap()].clone()})
                    } else if c == '"' {
                        state = TokenizeState::STRING;
                    } else if c == '\'' {
                        state = TokenizeState::COMMENT;
                    }
                }
            },
            TokenizeState::NUMBER => {
                if c.is_numeric() {
                    token.push(c);
                } else {
                    tokens.push(Token{text: token.clone(), r#type: TokenType::NUMBER});
                    token.clear();
                    state = TokenizeState::DEFAULT;
                    if char_tokens.contains(c) {
                        tokens.push(Token{text: String::from(c),
                            r#type: token_types[char_tokens.find(c).unwrap()].clone()})
                    } else if c.is_alphabetic() {
                        token.push(c);
                        state = TokenizeState::WORD;
                    } else if c == '"' {
                        state = TokenizeState::STRING;
                    } else if c == '\'' {
                        state = TokenizeState::COMMENT;
                    }
                }
            },
            TokenizeState::STRING => {
                if c == '"' {
                    tokens.push(Token{text: token.clone(), r#type: TokenType::STRING});
                    token.clear();
                    state = TokenizeState::DEFAULT;
                } else {
                    token.push(c);
                }
            },
            TokenizeState::COMMENT => {
                if c == '\n' {
                    state = TokenizeState::DEFAULT;
                }
            }
        }
    }

    return tokens;
}

#[derive(Clone, Debug)]
enum TokenType {
    WORD, NUMBER, STRING, LABEL, LINE,
    EQUALS, OPERATOR, LEFT_PAREN, RIGHT_PAREN, EOF
}

#[derive(Clone, Debug)]
struct Token {
    text: String,
    r#type: TokenType
}

enum TokenizeState {
    DEFAULT, WORD, NUMBER, STRING, COMMENT
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        return Self {
            tokens,
            position: 0
        }
    }
}

struct Parser {
    tokens: Vec<Token>,
    position: usize
}

enum Value {
    Number(f64),
    String(String)
}

impl Value {
    fn to_string(&self) -> String {
        match self {
            Value::Number(value) => return value.to_string(),
            Value::String(value) => return value.clone()
        }
    }

    fn to_number(&self) -> f64 {
        match self {
            Value::Number(value) => return *value,
            Value::String(value) => return value.parse().unwrap()
        }
    }
    
    fn evaluate(self) -> Value { return self; }
}

impl Rasic {
    fn new() -> Self {
        return Self {
            variables: std::collections::HashMap::<String, Value>::new(),
            labels: std::collections::HashMap::<String, usize>::new(),
        };
    }

    fn interpret(&self, source: String) {
        let tokens = tokenize(source);
        dbg!(&tokens);
        let parser = Parser::new(tokens);
        let statements: Vec<String> = todo!("parser.parse(self.labels)");

        for current_statement in 0..statements.len() {
            todo!("statements[current_statement].execute();")
        }
    }
}

struct Rasic {
    variables: std::collections::HashMap<String, Value>,
    labels: std::collections::HashMap<String, usize>
}

fn read_file(path: &String) -> String {
    return std::fs::read_to_string(path).expect("Cannot read the file");
}