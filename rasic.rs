fn main() {
    let args = std::env::args().collect::<Vec<String>>();

    if args.len() != 2 {
        println!("Usage: rasic <script>");
        println!("Where <script> is a relative path to a .ras script to run.");
        return;
    }

    let contents = read_file(&args[1]);

    let mut rasic = Rasic::new();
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

#[derive(Debug, Clone, PartialEq)]
enum TokenType {
    WORD, NUMBER, STRING, LABEL, LINE,
    EQUALS, OPERATOR, LEFT_PAREN, RIGHT_PAREN, EOF
}

#[derive(Clone)]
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

    fn parse(&mut self, labels: &mut std::collections::HashMap<String, usize>) -> Vec<Statement> {
        let mut statements = Vec::<Statement>::new();

        loop {
            while self.match_token(TokenType::LINE) {}

            if self.match_token(TokenType::LABEL) {
                labels.insert(self.last(1).text, statements.len());
            } else if self.match_pair(TokenType::WORD, TokenType::EQUALS) {
                let name = self.last(2).text;
                let value = self.expression();
                statements.push(Statement::Assign(name, value));
            } else if self.match_name("print") {
                statements.push(Statement::Print(self.expression()));
            } else if self.match_name("input") {
                statements.push(Statement::Input(self.consume_token(TokenType::WORD).text));
            } else if self.match_name("goto") {
                statements.push(Statement::Goto(self.consume_token(TokenType::WORD).text))
            } else if self.match_name("if") {
                let condition = self.expression();
                self.consume_name("then");
                let label = self.consume_token(TokenType::WORD).text;
                statements.push(Statement::IfThen(condition, label))
            } else { break; }
        }

        return statements;
    }

    fn expression(&mut self) -> Expression {
        return self.operator();
    }

    fn operator(&mut self) -> Expression {
        let mut expression = self.atomic();

        while self.match_token(TokenType::OPERATOR) ||
              self.match_token(TokenType::EQUALS) {
            let operator = self.last(1).text.chars().nth(0).unwrap();
            let right = self.atomic();
            expression = Expression::Operator(Box::new(expression), operator, Box::new(right));
        }

        return expression;
    }

    fn atomic(&mut self) -> Expression {
        if self.match_token(TokenType::WORD) {
            return Expression::Variable(self.last(1).text);
        } else if self.match_token(TokenType::NUMBER) {
            return Expression::Literal(Value::Number(self.last(1).text.parse::<f64>().unwrap()))
        } else if self.match_token(TokenType::STRING) {
            return Expression::Literal(Value::String(self.last(1).text));
        } else if self.match_token(TokenType::LEFT_PAREN) {
            let expression = self.expression();
            self.consume_token(TokenType::RIGHT_PAREN);
            return expression;
        }
        panic!("Couldn't parse :(");
    }

    fn match_pair(&mut self, type1: TokenType, type2: TokenType) -> bool {
        if self.get(0).r#type != type1 { return false; }
        if self.get(1).r#type != type2 { return false; }
        self.position += 2;
        return true;
    }

    fn match_token(&mut self, r#type: TokenType) -> bool {
        if self.get(0).r#type != r#type { return false; }
        self.position += 1;
        return true;
    }

    fn match_name(&mut self, name: &str) -> bool {
        if self.get(0).r#type != TokenType::WORD { return false; }
        if self.get(0).text != name { return false; }
        self.position += 1;
        return true;
    }

    fn consume_token(&mut self, r#type: TokenType) -> Token {
        if self.get(0).r#type != r#type { panic!("Expected {:?}.", r#type); }
        self.position += 1;
        return self.tokens[self.position - 1].clone();
    }

    fn consume_name(&mut self, id: &str) -> Token {
        if !self.match_name(id) { panic!("Expected {}.", id); }
        return self.last(1);
    }

    fn last(&self, offset: usize) -> Token {
        return self.tokens[self.position - offset].clone();
    }

    fn get(&self, offset: usize) -> Token {
        if self.position + offset >= self.tokens.len() {
            return Token{text: String::new(), r#type: TokenType::EOF};
        }
        return self.tokens[self.position + offset].clone();
    }
}

struct Parser {
    tokens: Vec<Token>,
    position: usize
}

#[derive(Clone)]
enum Statement {
    Print(Expression),
    Input(String),
    Assign(String, Expression),
    Goto(String),
    IfThen(Expression, String)
}

impl Statement {
    fn execute(self, env: &mut Rasic) {
        match self {
            Statement::Print(expression) => {
                println!("{}", expression.evaluate(&env.variables).to_string());
            },
            Statement::Input(name) => {
                let mut input = String::new();
                env.line_in.read_line(&mut input);

                let value = input.parse::<f64>();
                if value.is_ok() {
                    env.variables.insert(name, Value::Number(value.unwrap()));
                } else {
                    env.variables.insert(name, Value::String(input.trim().to_string()));
                }
            },
            Statement::Assign(name, value) => {
                env.variables.insert(name, value.evaluate(&env.variables));
            },
            Statement::Goto(ref label) => {
                if env.labels.contains_key(label) {
                    env.current_statement = env.labels[label]
                }
            },
            Statement::IfThen(condition, ref label) => {
                if env.labels.contains_key(label) {
                    let value = condition.evaluate(&env.variables).to_number();
                    if value != 0. {
                        env.current_statement = env.labels[label]
                    }
                }
            }
        }
    }
}

#[derive(Clone)]
enum Expression {
    Literal(Value),
    Variable(String),
    Operator(Box<Expression>, char, Box<Expression>)
}

impl Expression {
    fn evaluate(self, variables: &std::collections::HashMap<String, Value>) -> Value {
        match self {
            Expression::Variable(ref name) => {
                if variables.contains_key(name) {
                    return variables[name].clone();
                }
                return Value::Number(0.)
            },
            Expression::Operator(left, operator, right) => {
                let left_val = left.evaluate(variables);
                let right_val = right.evaluate(variables);

                match operator {
                    '=' => {
                        if matches!(left_val, Value::Number(_)) {
                            return Value::Number(if left_val.to_number() ==
                                                    right_val.to_number() {1.} else {0.});
                        } else {
                            return Value::Number(if left_val.to_string() ==
                                                    right_val.to_string() {1.} else {0.});
                        }
                    },
                    '+' => {
                        if matches!(left_val, Value::Number(_)) {
                            return Value::Number(left_val.to_number() + right_val.to_number());
                        } else {
                            return Value::String(left_val.to_string() + &right_val.to_string());
                        }
                    },
                    '-' => return Value::Number(left_val.to_number() - right_val.to_number()),
                    '*' => return Value::Number(left_val.to_number() * right_val.to_number()),
                    '/' => return Value::Number(left_val.to_number() / right_val.to_number()),
                    '<' => {
                        if matches!(left_val, Value::Number(_)) {
                            return Value::Number(if left_val.to_number() <
                                                    right_val.to_number() {1.} else {0.});
                        } else {
                            return Value::Number(if left_val.to_string() <
                                                    right_val.to_string() {1.} else {0.});
                        }
                    },
                    '>' => {
                        if matches!(left_val, Value::Number(_)) {
                            return Value::Number(if left_val.to_number() >
                                                    right_val.to_number() {1.} else {0.});
                        } else {
                            return Value::Number(if left_val.to_string() >
                                                    right_val.to_string() {1.} else {0.});
                        }
                    },
                    _ => panic!("Unknown operator.")
                }
            },
            Expression::Literal(value) => return value.evaluate()
        }
    }
}

#[derive(Clone)]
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
            line_in: std::io::stdin(),
            current_statement: 0
        };
    }

    fn interpret(&mut self, source: String) {
        let tokens = tokenize(source);

        let mut parser = Parser::new(tokens);
        let statements = parser.parse(&mut self.labels);

        self.current_statement = 0;
        while self.current_statement < statements.len() {
            let this_statement = self.current_statement;
            self.current_statement += 1;
            statements[this_statement].clone().execute(self);
        }
    }
}

struct Rasic {
    variables: std::collections::HashMap<String, Value>,
    labels: std::collections::HashMap<String, usize>,
    line_in: std::io::Stdin,
    current_statement: usize
}

fn read_file(path: &String) -> String {
    return std::fs::read_to_string(path).expect("Cannot read the file");
}