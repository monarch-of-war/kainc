// expression
// → literal
// | unary
// | binary
// | grouping ;

// literal→ string | T::True | T::False | T::Nil;
// string-> Number |  String;
//
// grouping→ T::LeftParen expression T::RightParen ;
// unary→ ( T::Minus | T::Bang ) expression ;
// binary→ expression operator expression ;
// operator→ T::EqualEqual | T::NotEqual | T::LessThan | T::LessEqual | T::GreaterThan | T::GreaterEqual
//          T::Plus | T::Minus | T::Star | T::Slash

/*
 * #######################Context Free Grammar#######################
 * ##Literals
 * exp -> literal
 * literal -> string
 * literal -> T:True
 * literal -> T:False
 * literal -> T:Nil
 * string -> T:Number
 * string -> T:Str
 *  therefore::: literal -> string | T:True | T:False | T:Nil
 *
 * ##BinaryExpression
 * exp -> binexp
 * binexp -> T:True
 * binexp -> T:False
 * binexp -> T:Bang binexp
 * binexp -> binexp T:And binExp
 * binexp -> binexp T:Or binExp
 * binepx -> T:LParen binexp T:RParen
 *  therefore::: binexp -> T:True | T:False | T:Bang binexp | binexp T:And binExp | binexp T:Or binExp | T:LParen binexp T:RParen
 *
 * ##Binary operation Precedence level
 * exp -> equality
 * equality -> comparison (T:BangEqual | T:EqualEqual) comparison
 * comparison -> term (T::EqualEqual | T::NotEqual | T::LessThan | T::LessEqual | T::GreaterThan | T::GreaterEqual) term
 * term -> factor (T:Plus | T:Minus) factor
 * factor -> unary (T:Star | T:Slash) unary
 * unary -> (T:Bang | T:Minus) unary | primary
 * primary -> string | number | "true" | "false" | "nil" | T:LParen exp T:RParen
 *
 *  therefore exp -> exp T:Plus exp | exp T:Minus exp
 *
 * ##If
 * stmt -> if
 * if -> T:If T:LParen binexp T:RParen T:LBrace stmt T:RBrace
 * if -> T:If T:LParen binexp T:RParen T:LBrace stmt T:RBrace T:Else T:LBrace stmt T:RBrace
 * if -> T:If T:LParen binexp T:RParen T:LBrace stmt T:RBrace T:Else T:If binexp T:LBrace stmt T:RBrace
 *
 *  therefore::: if ->  T:If T:LParen binexp T:RParen T:LBrace stmt T:RBrace |
 *                      T:If T:LParen binexp T:RParen T:LBrace stmt T:RBrace T:Else T:LBrace stmt T:RBrace |
 *                      T:If T:LParen binexp T:RParen T:LBrace stmt T:RBrace T:Else T:If binexp T:LBrace stmt T:RBrace
 *
 * ##While
 * stmt -> while
 * while -> T:While T:LParen binexp T:RParen T:LBRACE stmt T:RBrace
 * while -> T:While T:LParen binexp T:RParen
 *  therefore while ->  T:While T:LParen binexp T:RParen T:LBRACE stmt T:RBrace |
 *                      T:While T:LParen binexp T:RParen
 *
 *
 */
#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(unused_imports)]

use crate::scanner::{Scanner, Token, TokenType, TokenType::*};
use std::fmt::{self, write};

#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

// === Minimal expression grammar (recursive descent) ===
// expression     → equality ;
// equality       → comparison ( ( "!=" | "==" ) comparison )* ;
// comparison     → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
// term           → factor ( ( "-" | "+" ) factor )* ;
// factor         → unary ( ( "/" | "*" ) unary )* ;
// unary          → ( "!" | "-" ) unary | primary ;
// primary        → literal
// literal        → NUMBER | STRING | "true" | "false" | "nil"
//                | IDENTIFIER | "(" expression ")" ;

#[derive(Debug)]
pub enum LiteralValue {
    Number(f32),
    String(String),
    Bool(bool),
    Nil,
}

pub enum Expression {
    Binary(Box<Expression>, Token, Box<Expression>),
    Unary(Token, Box<Expression>),
    Literal(LiteralValue),
    Grouping(Box<Expression>),
    Variable(String),
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expression::Binary(left, op, right) => {
                write!(f, "({} {} {})", left, op.literal.as_ref().unwrap(), right)
            }
            Expression::Grouping(grp) => write!(f, "group ({})", grp),
            Expression::Literal(lit) => write!(f, "{:?}", lit),
            Expression::Variable(var) => write!(f, "var {}", var),
            Expression::Unary(op, right) => {
                write!(f, "({} {})", op.literal.as_ref().unwrap(), right)
            }
        }
    }
}

impl Parser {
    pub fn new(scanner: &Scanner) -> Self {
        Self {
            tokens: scanner.tokens.clone(),
            current: 0,
        }
    }
    fn expression(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        let mut expr = self.comparison()?;
        while self.match_token(&[BANG_EQUAL, EQUAL_EQUAL]) {
            let operator = self.previous();
            let right = self.comparison()?;
            expr = Expression::Binary(Box::new(expr), operator, Box::new(right));
        }

        Ok(expr)
    }

    // comparison     → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
    fn comparison(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        let mut expr = self.term()?;
        while self.match_token(&[GREATER, GREATER_EQUAL, LESS, LESS_EQUAL]) {
            let operator = self.previous();
            let right = self.term()?;
            expr = Expression::Binary(Box::new(expr), operator, Box::new(right));
        }
        Ok(expr)
    }

    // term           → factor ( ( "-" | "+" ) factor )* ;
    fn term(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        let mut expr = self.factor()?;
        while self.match_token(&[MINUS, PLUS]) {
            let operator = self.previous();
            let right = self.factor()?;
            expr = Expression::Binary(Box::new(expr), operator, Box::new(right));
        }

        Ok(expr)
    }

    // factor         → unary ( ( "/" | "*" ) unary )* ;
    fn factor(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        let mut expr = self.unary()?;
        while self.match_token(&[SLASH, STAR]) {
            let operator = self.previous();
            let right = self.unary()?;
            expr = Expression::Binary(Box::new(expr), operator, Box::new(right));
        }

        Ok(expr)
    }

    // unary          → ( "!" | "-" ) unary | primary ;
    fn unary(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        if self.match_token(&[BANG, MINUS]) {
            let operator = self.previous();
            let right = self.unary()?;
            return Ok(Expression::Unary(operator, Box::new(right)));
        }

        return self.primary();
    }

    // primary → NUMBER | STRING | "true" | "false" | "nil"
    //                | IDENTIFIER | "(" expression ")" ;
    fn primary(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        if self.match_token(&[TRUE]) {
            return Ok(Expression::Literal(LiteralValue::Bool(true)));
        }
        if self.match_token(&[FALSE]) {
            return Ok(Expression::Literal(LiteralValue::Bool(false)));
        }

        if self.match_token(&[NIL]) {
            return Ok(Expression::Literal(LiteralValue::Nil));
        }

        if self.match_token(&[IDENTIFIER]) {
            return Ok(Expression::Variable(self.previous().literal.unwrap()));
        }

        if self.match_token(&[STRING, NUMBER]) {
            // wanted a wa to use a closure to get for me a token that has its literal as a string from options
            return Ok(Expression::Literal(LiteralValue::String(
                self.previous().literal.unwrap(),
            )));
        }

        if self.match_token(&[LEFT_PAREN]) {
            let expr = self.expression()?;
            let consumation = self.consume(&RIGHT_PAREN, "Expected ')' after expression");
            match consumation {
                Ok(_) => return Ok(Expression::Grouping(Box::new(expr))),
                Err(error) => return Err(error),
            }
        }

        return Err("Could not parse the given input expression".into());
    }

    fn consume(
        &mut self,
        token_type: &TokenType,
        message: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.check(token_type) {
            self.advance();
            Ok(())
        } else {
            return Err(message.into());
        }
    }

    fn match_token(&mut self, types: &[TokenType]) -> bool {
        //I do not know for now if the return will close the whole function or its a yielded value
        // for each loop of values t:TokenType in iterator types:&[TokenType]
        // that can be ANDed for the final return of the function
        for t in types {
            if self.check(&t) {
                self.advance();
                return true;
            }
        }

        return false;
    }

    fn check(&mut self, t: &TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }

        &self.peek().kind == t
    }

    fn advance(&mut self) {
        self.current += 1;
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn previous(&self) -> Token {
        let current = self.current - 1;
        self.tokens[current].clone()
    }

    fn is_at_end(&mut self) -> bool {
        self.tokens[self.current].kind == TokenType::EOF
    }

    pub fn parse(&mut self) -> Result<Expression, Box<dyn std::error::Error>> {
        self.expression()
    }
}
