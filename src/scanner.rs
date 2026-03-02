#[derive(Debug)]
pub enum TokenType{
    // Single-character tokens.
    LEFT_PAREN, RIGHT_PAREN, LEFT_BRACE, RIGHT_BRACE,
    COMMA, DOT, MINUS, PLUS, SEMICOLON, SLASH, STAR,

    // One or two character tokens.
    BANG, BANG_EQUAL,
    EQUAL, EQUAL_EQUAL,
    GREATER, GREATER_EQUAL,
    LESS, LESS_EQUAL,


    // Literals.
    IDENTIFIER, STRING, NUMBER,

    // Keywords.
    AND, CLASS, ELSE, FALSE, FUN, FOR, IF, NIL, OR,
    PRINT, RETURN, SUPER, THIS, TRUE, VAR, WHILE,
    EOF
}


#[derive(Debug)]
pub struct Token{
    kind: TokenType,
    /*lexeme: String,*/
    literal: Option<String>,
    //line: usize,
}


impl Token{
    pub fn new(kind: TokenType, /*lexeme: &str*/literal: Option<&str>, /*line: usize*/) -> Self{
        if let Some(lit) = &literal{
            Self{
                kind,
                // lexeme: lexeme.to_string(),
                literal: Some(lit.to_string()),
                // line,
            }
            }else{
                Self{
                    kind,
                    literal: None
                }
            }
    }

    pub fn to_string(&self)-> String{
        if let Some(literal) = &self.literal{
            format!("{:?} {}", self.kind /*self.lexeme*/,literal)
        }else{
            format!("{:?}", self.kind /*self.lexeme*/)
        }
    }
}

#[derive(Debug)]
pub struct Scanner{
    source: Vec<char>,
    tokens: Vec<Token>,
    current: usize,
}

impl Scanner{
    pub fn new(source: String) -> Self{
        let content = source.chars().collect::<Vec<_>>();
        Self{
            source: content,
            tokens: Vec::new(),
            current: 0,
        }
    }

    fn current(&self) -> usize{
        self.current
    }

    pub fn get_char(&mut self) -> char{
        let size = self.current();
        let character = self.source[size];
        self.current += 1;
        character
    }

    fn add_token(&mut self, kind: TokenType, literal: Option<&str>){
        let token = Token::new(kind, literal);
        self.tokens.push(token);
    }

    /*
     * I want the functionality to infer the type of token(kind) by looking forward to the next char
     * in the case of a char that can be used for two different token kinds, like the equal char which
     * starts at the beginning of a equal tokenkind for assignments and equal_equal for value comparison.
     * the fn next_char() will help me look up the next char for such cases to infer the correct type.
     */
    fn next_char(&mut self) -> char{
        if !self.is_at_end(){
            let count = self.current();
            self.source[count]
        }else{
            let count = self.current() -1;
            self.source[count]
        }
    }

    pub fn scan_char(&mut self){
        while(!self.is_at_end()){
            let char = self.get_char();
            match char {
                '(' => self.add_token(TokenType::LEFT_PAREN, Some("(")),
                ')' => self.add_token(TokenType::RIGHT_PAREN, Some(")")),
                '{' => self.add_token(TokenType::LEFT_BRACE, Some("{")),
                '}' => self.add_token(TokenType::RIGHT_BRACE, Some("}")),
                ',' => self.add_token(TokenType::COMMA, Some(",")),
                '.' => self.add_token(TokenType::DOT, Some(".")),
                '-' => self.add_token(TokenType::MINUS, Some("-")),
                '+' => self.add_token(TokenType::PLUS, Some("+")),
                ';' => self.add_token(TokenType::SEMICOLON, Some(";")),
                '/' => self.add_token(TokenType::SLASH, Some("/")),
                '*' => self.add_token(TokenType::STAR, Some("*")),
                 '!'  =>{
                     match self.next_char(){
                         '=' => self.add_token(TokenType::BANG_EQUAL, Some("!=")),
                         _ => self.add_token(TokenType::BANG, Some("!")),
                     }
                 },
                 '=' =>{
                     match self.next_char(){
                         '=' => self.add_token(TokenType::EQUAL_EQUAL, Some("==")),
                         _ => self.add_token(TokenType::EQUAL, Some("=")),
                     }
                 },
                 '<' =>{
                     match self.next_char(){
                         '=' => self.add_token(TokenType::LESS_EQUAL, Some("<=")),
                         _ => self.add_token(TokenType::LESS, Some("<")),
                     }
                 }
                 '>' => {
                     match self.next_char(){
                         '=' => self.add_token(TokenType::GREATER_EQUAL, Some(">=")),
                         _ => self.add_token(TokenType::GREATER, Some(">")),
                     }
                 },
                 _ => invalid_token_err(),
            }
        }
    }


    fn is_at_end(&self)-> bool{
        self.current >= self.source.len()
    }
}

trait CharType {
    fn is_alphabetic(c: char) -> bool;
    fn is_numeric(c: char) -> bool;
    fn is_alphanumeric(c: char) -> bool;
}

impl CharType for char{
    fn is_alphabetic(c: char)-> bool{
        (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c == '_')
    }

    fn is_numeric(c: char) -> bool{
        (c >= '0' ) && (c <= '9')
    }

    fn is_alphanumeric(c: char) -> bool{
        c.is_alphabetic() || c.is_numeric()
    }
}


fn invalid_token_err(){
    eprintln!("Unexpected character input");
}
