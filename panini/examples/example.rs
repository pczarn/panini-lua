extern crate panini;
use panini::grammar;

fn main() {
    let grammar = grammar! {
        start ::= start ~ decl;
        start ::= decl;
        decl ::= rule;
        decl ::= lexer_;
        rule ::= ident ~ bnf_op ~ semicolon;
        rule ::= ident ~ bnf_op ~ action ~ semicolon;
        rule ::= ident ~ bnf_op ~ rhs ~ semicolon;
        rhs ::= rhs ~ pipe ~ alt2;
        rhs ::= alt2;
        alt2 ::= alt;
        alt2 ::= alt ~ action;
        alt ::= alt ~ tilde_op ~ fragment;
        alt ::= fragment;
        fragment ::= ident ~ op_plus;
        fragment ::= ident ~ op_mul;
        fragment ::= ident;
        fragment ::= string;
        fragment ::= ident ~ lparen ~ string ~ rparen;
        lexer_ ::= lexer_keyword ~ lbrace ~ rules ~ rbrace;
        action ::= gt_op ~ ident;
        rules ::= rule;
        rules ::= rules ~ rule;

        lexer {
            tilde_op ::= "~";
            bnf_op ::= "::=";
            ident ::= Regexp("[a-zA-Z][a-zA-Z0-9_]*");
            gt_op ::= ">";
            string ::= Regexp("\"\\w+\"");
            lparen ::= "(";
            rparen ::= ")";
            ignore ::= " ";
        }
    };
    println!("{:?}", grammar.parse("a ::= \"xyz\";"));
}
