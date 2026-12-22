use crate::lexer::token::{Token, TokenType};

pub mod token;

pub struct Lexer {
    input: &'static str,
    ch: char,
}

impl Lexer {

    fn new(source_code: &'static str) -> Lexer {
        let mut lex = Lexer {input: source_code, ch: '0'};
        lex.read_char();
        
        lex
    }
    
    fn read_char(& mut self) {   
        if self.ch == '\0' {
            return
        } else {
            self.ch = self.input.chars().next().unwrap();
        }
    }
    
    fn next_token(&self) -> Token {
        
        // Check what the self.ch is
        // if it matches something in the TokenType.to_literal
        // mapping, create a token with that type and return it
        
    }
    
}



#[cfg(test)]
mod lexer_tests {
    use super::*;
    use crate::lexer::token::*;

    const INPUT: &str = "=+(){},;";

    struct Tests {
        expected_type: TokenType,
        expected_literal: &'static str,
    }
    
    #[test]
    fn test_next_token() {
        
        let test_assignment = Tests {
            expected_type: TokenType::Assignment,
            expected_literal: "=",
        };
        
        let test_add = Tests {
            expected_type: TokenType::Plus,
            expected_literal: "+",
        };
        
        let test_left_paren = Tests {
            expected_type: TokenType::LeftParen,
            expected_literal: "(",
        };
        
        let test_right_paren = Tests {
            expected_type: TokenType::RightParen,
            expected_literal: ")",
        };
        
        let test_left_brace = Tests {
            expected_type: TokenType::LeftBrace,
            expected_literal: "{",
        };
        
        let test_right_brace = Tests {
            expected_type: TokenType::RightBrace,
            expected_literal: "}",
        };
        
        let test_comma = Tests {
            expected_type: TokenType::Comma,
            expected_literal: ",",
        };
        
        let test_semicolon = Tests {
            expected_type: TokenType::Semicolon,
            expected_literal: ";",
        };
        
        let cases: [Tests; 8] = [
            test_assignment,
            test_add,
            test_left_paren,
            test_right_paren,
            test_left_brace,
            test_right_brace,
            test_comma,
            test_semicolon,
        ];
        
        let lex: Lexer = super::Lexer::new(INPUT);
        
        for test in cases {
            
            let tok: Token = lex.next_token();
            
            assert_eq!(tok.token_type, test.expected_type);
            assert_eq!(tok.literal, test.expected_literal);
        }
    }
}