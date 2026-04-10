#![feature(proc_macro_span)]
 
extern crate proc_macro;
use std::iter;

use cfg::{Cfg, classify};
use cfg_load::{CfgLoadAdvancedExt, LoadError};
use gearley::DefaultGrammar;
use proc_macro::{TokenStream, TokenTree, Span, Delimiter};

fn explicit_delimiters(delim: Delimiter) -> Option<(char, char)> {
    match delim {
        Delimiter::Parenthesis => Some(('(', ')')),
        Delimiter::Brace => Some(('{', '}')),
        Delimiter::Bracket => Some(('[', ']')),
        // FIXME(eddyb) maybe encode implicit delimiters somehow?
        // One way could be to have an opaque `FlatToken` variant,
        // containing the entire group, instead of exposing its contents.
        Delimiter::None => None
    }
}

fn flatten(stream: TokenStream, out: &mut Vec<(String, Span, bool)>) {
    for tt in stream {
        let flat = match tt {
            TokenTree::Group(tt) => {
                let stream = tt.stream();
                let spans = (tt.span_open(), tt.span_close());
                let delimiters = explicit_delimiters(tt.delimiter());
                if let Some((open, _)) = delimiters {
                    out.push((open.to_string(), spans.0, true));
                }
                flatten(stream, out);
                if let Some((_, close)) = delimiters {
                    (close.to_string(), spans.1, true)
                } else {
                    continue;
                }
            }
            TokenTree::Ident(tt) => (tt.to_string(), tt.span(), true),
            TokenTree::Punct(tt) => {
                let is_colon = tt.as_char() == ':';
                (tt.to_string(), tt.span(), !is_colon)
            }
            TokenTree::Literal(tt) => (tt.to_string(), tt.span(), true),
        };
        out.push(flat);
    }
}

#[proc_macro]
pub fn grammar(stream: TokenStream) -> TokenStream {
    let mut input = vec![];
    flatten(stream, &mut input);
    let mut code = String::new();
    let mut spans = vec![];
    let mut input_iter = input.into_iter().peekable();
    while let Some((ref s, span, append)) = input_iter.next() {
        code.push_str(s);
        let is_lone_colon = s == ":" && Some(span.byte_range().end) != input_iter.peek().map(|&(_, span, _)| span.byte_range().start);
        if append || is_lone_colon {
            spans.push(span);
            code.push('\n');
        }
    }
    match Cfg::load_advanced(&code) {
        Ok(mut advanced_grammar) => {
            let default_grammar = DefaultGrammar::from_grammar(advanced_grammar.cfg);
            let serialized = miniserde::json::to_string(&default_grammar);
            advanced_grammar.lexer_map.compute();
            eprintln!("{:?}", advanced_grammar.lexer_map);
            let tokenize = miniserde::json::to_string(&advanced_grammar.lexer_map.into_serializable());
            eprintln!("{}", tokenize);
            // let tokenize: String = advanced_grammar.lexer_map.classes.iter().map(|(classes, sym)| format!("(&[{}], {}),", classes.iter().map(|(a, b)| format!("('{}', '{}'),", a, b)).collect::<String>(), sym.usize())).collect();
            const CODE: &'static str = r#"
                use panini_runtime::*;
                struct Parser<F> { grammar: DefaultGrammar, classify: Classify<F> }
                #[derive(Debug)]
                struct Value;
                #[derive(Debug)]
                enum ParseError {
                    Classify(usize, char),
                    Parse(panini_runtime::ParseError),
                    ParseFinish,
                }
                impl<F> Parser<F>
                    where F: Fn(char) -> &'static [u32]
                {
                    fn new(grammar: &str, classify: Classify<F>) -> Self {
                        Self { grammar: json::from_str(grammar).unwrap(), classify }
                    }
                    fn parse(&self, s: &str) -> Result<Value, ParseError> {
                        let tokens = self.classify(s)?;
                        println!("{:?}", tokens);
                        let mut rec: Recognizer<&'_ DefaultGrammar, Bocage> =
                            Recognizer::with_forest(&self.grammar, Bocage::new(&self.grammar));
                        let finished = rec.parse(&tokens[..]).map_err(|e| ParseError::Parse(e))?;
                        if !finished {
                            return Err(ParseError::ParseFinish);
                        }
                        Ok(Value)
                    }
                    fn classify(&self, s: &str) -> Result<Vec<Symbol>, ParseError> {
                        s.chars().enumerate().map(|(i, ch)| self.classify_char(i, ch)).collect()
                    }
                    fn classify_char(&self, i: usize, ch: char) -> Result<Symbol, ParseError> {
                        if let Some(sym) = self.classify.get(ch).next() {
                            Ok(sym)
                        } else {
                            Err(ParseError::Classify(i, ch))
                        }
                    }
                }
            "#;
            format!(r###"
                {{ {} Parser::new(r##"{}"##, classify!({})) }}
            "###, CODE, serialized, tokenize).parse().unwrap()
        }
        Err(load_error) => {
            match load_error {
                LoadError { reason, line, col, token } => {
                    let result: TokenStream = format!(r##"compile_error!("{}")"##, reason).parse().unwrap();
                    let mut result2 = TokenStream::new();
                    for mut token in result.into_iter() {
                        if line != 0 {
                            token.set_span(spans[line as usize - 1]);
                        }
                        result2.extend(iter::once(token));
                    }
                    result2
                }
            }
        }
    }
    // let mut input = vec![];
    // flatten(stream, &mut input);
    // let mut lua = Command::new("lua5.4")
    //     .arg("../panini.lua")
    //     .stdin(Stdio::piped())
    //     .stdout(Stdio::piped())
    //     .spawn()
    //     .unwrap();
    // if let Some(mut stdin) = lua.stdin.take() {
    //     // Write a string into stdin
    //     stdin.write_all(b"Hello from Rust!\n").unwrap();
    // }
    // let lua_output = lua.wait_with_output().unwrap();

    // match lua_output.status.code() {
    //     Some(0) => String::from_utf8_lossy(&lua_output.stdout).parse().unwrap(),
    //     Some(code) => panic!("Error {}", code),
    //     None => panic!("None")
    // }
    
}
