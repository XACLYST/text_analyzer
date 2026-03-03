//A program for portfolio
//It is a mini-project of a tiny DIY 'grepg' tool
//Now it is only a tool for files on your PC
//But it is very easy to make it work like a parser
//Which is able to search information on the web-page with the address, taken from user's input

use std::fs;
use std::io::stdin;
use colored::Colorize;

//Just a function not to make several copies of this function in the main()
fn input() -> String {
    let mut inp = String::new();
    stdin().read_line(&mut inp).unwrap();
    inp.trim().to_string()
}

fn parse_text(text: String, key: &String) -> Vec<String> {
    //Remaking all the contents in the Vec<String> type, splitting in '.', '?', '!'
    let sentences: Vec<String> = text.split(|c| c == '.' || c == '?' || c == '!').map(|text| text.to_string()).collect();

    let mut result_vec: Vec<String> = vec![];

    //There we are searching through all the array to check if a sentence has a keyword
    //If it does, we are adding this sentence to the new array which will be our output
    //If it does not, we just skip the sentence

    for sentence in sentences.iter() {
        if sentence.contains(key) {
            result_vec.push(sentence.to_string());
        }
        else {
            continue;
        }
    }

    result_vec
}

fn main() {
    println!("Введите путь к файлу: ");
    let path = input();

    //Getting a file at the path added by a user
    let contents = fs::read_to_string(path).unwrap();

    println!("Выберите какие знаки/символы/словосочетания и т.д. нужно найти: ");
    let key = input();

    //Why don't we just print all the sentences? Why are we splitting it into words?
    //The answer is very simple:
    //I don't know another way to make the keyword in the sentence highlighted/colored
    //By the way, this is why we needed to use the crate 'colored'

    let result = parse_text(contents, &key);
    for sentence in result.iter() {
        for word in sentence.split(' ').map(|word| word.to_string()) {
            if !word.contains(&key) {
                //All the words but the keyword are just being printed
                print!("{} ", word);
            }
            else {
                //As you see, the keyword is red
                print!("{} ", word.red());
            }
        }
    }
}