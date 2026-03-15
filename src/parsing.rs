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

struct Parser {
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

enum LiteralValue {
    Number(f32),
    String(String),
    Bool(bool),
    Nil,
}

enum Expression {
    Binary(Box<Expression>, Token, Box<Expression>),
    Unary(Token, Box<Expression>),
    Literal(LiteralValue),
    Grouping(Box<Expression>),
}
impl Parser {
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
}
