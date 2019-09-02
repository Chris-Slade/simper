mod import;

use pest::iterators::Pair;
use pest::Parser;
use pest_derive::Parser;

use import::Import;

#[derive(Parser)]
#[grammar = "imports.pest"]
struct MyParser;

const TEST: &'static str = "\
import someDefault from 'test';
import { foo, bar } from 'test2';
import { foo, bar /* important */ } from 'test2'; // test comment
// test comment 2
import * as everything from 'test3'; /* inline comment */
import \"someModule\";
";

fn format(token: Pair<'_, Rule>) -> &str {
    // TODO Sort items inside of import_clause, re-emit values with normalized whitespace
    return token.as_str();
}

fn main() {
    let result = MyParser::parse(Rule::imports, TEST)
        .unwrap_or_else(|e| panic!("{}", e));
    let mut imports: Vec<Import> = Vec::new();
    let mut import = Import::new();
    let mut other_lines: Vec<&str> = Vec::new();
    for token in result {
        match token.as_rule() {
            Rule::COMMENT => {
                import.comments.push(token.as_str());
            }
            Rule::import_decl => {
                import.import = Some(format(token));
                imports.push(import);
                import = Import::new();
            }
            _ => {
                other_lines.push(token.as_str());
            }
        }
    }

    println!("Imports: {:?}, other_lines: {:?}", imports, other_lines); // XXX
    for import in imports {
        for comment in import.comments {
            println!("{}", comment);
        }
        println!("{}", import.import.unwrap());
    }

    for other_line in other_lines {
        println!("{}", other_line);
    }
}
