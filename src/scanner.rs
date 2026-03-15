/* kain-interpreter/src/scanner.rs */
#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(unused_imports)]
use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Single-character tokens.
    LEFT_PAREN,
    RIGHT_PAREN,
    LEFT_BRACE,
    RIGHT_BRACE,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,

    // One or two character tokens.
    BANG,
    BANG_EQUAL,
    EQUAL,
    EQUAL_EQUAL,
    GREATER,
    GREATER_EQUAL,
    LESS,
    LESS_EQUAL,

    //comments
    COMMENT,

    // Literals.
    IDENTIFIER,
    STRING,
    NUMBER,

    // Keywords.
    AND,
    CLASS,
    ELSE,
    FALSE,
    FUN,
    FOR,
    IF,
    NIL,
    OR,
    PRINT,
    RETURN,
    SUPER,
    THIS,
    TRUE,
    VAR,
    WHILE,
    EOF,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenType,
    /*lexeme: String,*/
    pub literal: Option<String>,
    //line: usize,
}

type KeyWords = HashMap<String, TokenType>;

static KEYWORD: OnceLock<KeyWords> = OnceLock::new();

impl Token {
    pub fn new(
        kind: TokenType,
        /*lexeme: &str*/ literal: Option<&str>, /*line: usize*/
    ) -> Self {
        if let Some(lit) = &literal {
            Self {
                kind,
                // lexeme: lexeme.to_string(),
                literal: Some(lit.to_string()),
                // line,
            }
        } else {
            Self {
                kind,
                literal: None,
            }
        }
    }

    pub fn to_string(&self) -> String {
        if let Some(literal) = &self.literal {
            format!("{:?} {}", self.kind /*self.lexeme*/, literal)
        } else {
            format!("{:?}", self.kind /*self.lexeme*/)
        }
    }

    pub fn raw_string(&self) -> String {
        if let Some(literal) = &self.literal {
            format!("{}", /*self.lexeme*/ literal)
        } else {
            format!("NONE" /*self.lexeme*/)
        }
    }
}

#[derive(Debug)]
pub struct Scanner {
    source: Vec<char>,
    pub tokens: Vec<Token>,
    current: usize,
}

impl Scanner {
    pub fn new(source: String) -> Self {
        /* Because I do not want to get into the rabbithole of statics in rust, let me define the
         * initialization of the keywords when the scanner id initialized.
         */
        KEYWORD.get_or_init(|| {
            let mut key_word = HashMap::new();
            key_word.insert("and".to_string(), TokenType::AND);
            key_word.insert("class".to_string(), TokenType::CLASS);
            key_word.insert("else".to_string(), TokenType::ELSE);
            key_word.insert("false".to_string(), TokenType::FALSE);
            key_word.insert("fun".to_string(), TokenType::FUN);
            key_word.insert("for".to_string(), TokenType::FOR);
            key_word.insert("if".to_string(), TokenType::IF);
            key_word.insert("nil".to_string(), TokenType::NIL);
            key_word.insert("or".to_string(), TokenType::OR);
            key_word.insert("print".to_string(), TokenType::PRINT);
            key_word.insert("return".to_string(), TokenType::RETURN);
            key_word.insert("super".to_string(), TokenType::SUPER);
            key_word.insert("this".to_string(), TokenType::THIS);
            key_word.insert("true".to_string(), TokenType::TRUE);
            key_word.insert("var".to_string(), TokenType::VAR);
            key_word.insert("while".to_string(), TokenType::WHILE);
            key_word.insert("eof".to_string(), TokenType::EOF);
            key_word
        });

        let content = source.chars().collect::<Vec<_>>();
        Self {
            source: content,
            tokens: Vec::new(),
            current: 0,
        }
    }

    fn current(&self) -> usize {
        self.current
    }

    fn char(&self, index: usize) -> char {
        self.source[index]
    }

    pub fn get_char(&mut self) -> char {
        let size = self.current();
        let character = self.source[size];
        if self.is_at_end() {
            self.current = self.current;
        } else {
            self.current += 1;
        }
        character
    }

    fn add_token(&mut self, kind: TokenType, literal: Option<&str>) {
        let token = Token::new(kind, literal);
        self.tokens.push(token);
    }

    /*
     * I want the functionality to infer the type of token(kind) by looking forward to the next char
     * in the case of a char that can be used for two different token kinds, like the equal char which
     * starts at the beginning of a equal tokenkind for assignments and equal_equal for value comparison.
     * the fn next_char() will help me look up the next char for such cases to infer the correct type.
     */
    fn next_char(&mut self) -> char {
        if !self.is_at_end() {
            let count = self.current();
            self.source[count]
        } else {
            let count = self.current() - 1;
            self.source[count]
        }
    }

    /*
     * I add the peek function as is the practice of craftyourowninterpreter. Currently it performs
     * the same function as next_char but I will use it latter when I add debug reporting with printing
     * of the line where the character or token that is invalid is located.
     */
    fn peek(&mut self) -> char {
        if self.is_at_end() {
            return '\0';
        }
        return self.get_char();
    }

    /*
     * Lex string, starting from a double quote to the end of the quotation
     * use peek in a while loop with condition if the end is not met, searching for the closing
     * quotation mark
     */

    /* substring method to conveniently deal with tokens that span multiple characters */
    fn substring(&mut self, start: usize, end: usize) -> String {
        let substring = &self.source[start..end];
        // self.current = end + 1;
        // println!("start: {}", start);
        // println!("end: {}", end);
        substring.iter().collect::<String>()
    }

    /* substring for error handling without mutating the current field and thus the source */
    fn err_substring(&self, start: usize, end: usize) -> String {
        let substring = &self.source[start..end];
        substring.iter().collect::<String>()
    }

    fn lex_string(&mut self) -> Result<String, Box<dyn std::error::Error>> {
        let start = self.current();
        while !self.is_at_end() && self.peek() != '"' {
            self.get_char();
        }

        if self.is_at_end() {
            return Err("Unterminated string".into());
        }
        let current = self.current();
        let string = self.substring(start, current - 1);
        // let string = _string.to_string();
        Ok(string)
    }

    /*
     * lex number. loop while char is_numeric, calling get_char.
     * if it encounters a '.'(dot), it shoutld call the get_char method
     * and loop through the decimal part if the part satisfy is_numeric.
     *
     * NOTE: After 8 hours of frustration with the lex number function for an engineering mistake
     * I made while defining the peek() function which calls self.get_char() method, the numbers where partially
     * being scanned as the loop consumed a sequence o characters in the loop defnation and the body, thus some
     * chars were ignored as current jumped in an arbitrary manner. The get_char() method modifies the current
     * index field in the scanner, thus calling it in peek() also modifies the current index. Thus in a single
     * loop does the current field get modified twice. This is crazy!!@ (~^~). The amount of diagrammic representation
     * I've done, DAMN!!! I had to write the char() method which does not modify but simply returns the char at the current
     * index.
     */

    fn lex_number(&mut self) -> String /* Box<dyn std::error::Error>> */ {
        let start = self.current() - 1;
        while self.char(self.current()).is_numeric() {
            self.get_char();
        }

        let substr = self.substring(start, self.current());
        substr
    }

    fn lex_identifier(&mut self) -> String {
        let start = self.current() - 1;
        while char::is_alphanum(self.char(self.current())) {
            self.get_char();
        }

        let substr = self.substring(start, self.current());
        substr
    }

    pub fn scan_char(&mut self) {
        while !self.is_at_end() {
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
                '#' => {
                    while !self.is_at_end() && self.peek() != '\n' {
                        continue;
                    }
                }
                '!' => match self.next_char() {
                    '=' => {
                        self.add_token(TokenType::BANG_EQUAL, Some("!="));
                        self.get_char();
                    }
                    _ => self.add_token(TokenType::BANG, Some("!")),
                },
                '=' => match self.next_char() {
                    '=' => {
                        self.add_token(TokenType::EQUAL_EQUAL, Some("=="));
                        self.get_char();
                    }
                    _ => self.add_token(TokenType::EQUAL, Some("=")),
                },
                '<' => match self.next_char() {
                    '=' => {
                        self.add_token(TokenType::LESS_EQUAL, Some("<="));
                        self.get_char();
                    }
                    _ => self.add_token(TokenType::LESS, Some("<")),
                },
                '>' => match self.next_char() {
                    '=' => {
                        self.add_token(TokenType::GREATER_EQUAL, Some(">="));
                        self.get_char();
                    }
                    _ => self.add_token(TokenType::GREATER, Some(">")),
                },
                //String handling for the lexer
                '"' => match self.lex_string() {
                    Ok(string) => self.add_token(TokenType::STRING, Some(&string)),
                    Err(error) => eprintln!("Error occured: {error}"),
                },

                '\n' => continue,
                c => {
                    /* skipping over some meaningless characters from the scanner source */
                    if char::is_whitespace(c) {
                        continue;
                    }

                    //deal with a sequence of numbers rather than one number at a time
                    if c.is_numeric() {
                        let substr = self.lex_number();
                        self.add_token(TokenType::NUMBER, Some(&substr));
                        // match substr{
                        //     Ok(substr) => self.add_token(TokenType::NUMBER, Some(&substr)),
                        //     Err(error) => eprintln!("Error occured: {error}"),
                        // }
                    }
                    if char::is_alpha(c) {
                        let substr = self.lex_identifier();
                        let key_word = KEYWORD.get().unwrap();
                        if let Some(value) = key_word.get(&substr) {
                            self.add_token(value.clone(), Some(&substr));
                        } else {
                            self.add_token(TokenType::IDENTIFIER, Some(&substr));
                        }
                    }
                }
            }
        }

        self.add_token(TokenType::EOF, Some("EOF"));
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }
}

trait CharType {
    fn is_alpha(c: char) -> bool;
    fn is_num(c: char) -> bool;
    fn is_alphanum(c: char) -> bool;
    fn is_whitespace(c: char) -> bool;
}

impl CharType for char {
    fn is_alpha(c: char) -> bool {
        (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c == '_')
    }

    fn is_num(c: char) -> bool {
        (c >= '0') && (c <= '9')
    }

    fn is_alphanum(c: char) -> bool {
        char::is_alpha(c) || char::is_num(c)
    }

    fn is_whitespace(c: char) -> bool {
        c == '\n' || c == '\r' || c == ' ' || c == '\t'
    }
}

fn invalid_token_err(scanner: &Scanner) {
    let current = scanner.current();
    let substring = scanner.err_substring(current, current);
    eprintln!("Unexpected character input: {substring}");
}

// impl Iterator for Scanner{
//     type Item = Vec<char>;
//     fn next(&mut self)-> Option<<Scanner as Iterator>::Item>{
//         todo!()
//     }
// }

use std::fmt::Display;
impl Display for Scanner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#?}", self.tokens)
    }
}
