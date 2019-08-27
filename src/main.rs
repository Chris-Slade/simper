extern crate pest;
#[macro_use]
extern crate pest_derive;

use pest::Parser;

#[derive(Parser)]
#[grammar="imports.pest"]
struct MyParser;

const TEST: &'static str = "\
import someDefault from 'test';
import { foo, bar } from 'test2';
import { foo, bar /* important */ } from 'test2'; // test comment
// test comment 2
import * as everything from 'test3'; /* inline comment */
import \"someModule\";
";

fn main() {
    let result = MyParser::parse(Rule::imports, TEST)
        .unwrap_or_else(|e| panic!("{}", e));
    for token in result.clone() {
        println!("{:?}: {}", token.as_rule(), token.as_str());
    }
}
