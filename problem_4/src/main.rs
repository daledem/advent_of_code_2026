use std::io::Read;
use std::path::Path;
use std::fs::File;
use std::vec::Vec;

fn main() {
    let path: &Path = Path::new("input.txt");
    let mut file: File = File::open(path).unwrap();
    let mut buffer: Vec<u8> = Vec::new();
    let var_codes: Vec<&str>;

    if let Err(_) = file.read_to_end(&mut buffer) {
        return;
    }

    let binding: String = String::from_utf8(buffer).unwrap();
    var_codes = binding.lines().collect();

    let mut instructuins_count: i32 = 0;
    for code in &var_codes{
        instructuins_count += find_shortest_pattern(code)
        /*
        let num_of_questionmarks: usize = code.matches("?").count();
        if num_of_questionmarks >= code.len() - 1 {
            instructuins_count += 1;
            println!("codigo: {}", code);
        }else{
            let mut pattern:String  = String::new();
            let mut result: usize;
            for letter in code.chars() {
                if letter == '?' {
                    pattern.push('.');
                }else {
                    pattern.push(letter);
                }

                let re: Regex = Regex::new(&pattern).unwrap();
                result = re.find_iter(code).count();

                if result*pattern.len() >= code.len(){
                    println!("code: {}, instruct num: {}",code,pattern.len());
                    break;
                }
            }
        }
        */
    }

    println!("Resultado parte 1: {} instrucciones", instructuins_count);

    let full_code = var_codes.concat();
    let part_2_resutl: i32 = find_shortest_pattern(&full_code);

    println!("Resultado parte 1: {} instrucciones", part_2_resutl)

}


fn find_shortest_pattern(code: &str) -> i32{
    let mut jump: usize = 1;
    let mut j: usize;
    let mut i: usize;
    let mut count_disctinct: i32 = 0;
    let mut last_letter: char;

    while jump <= code.len(){
        j = 0;
        while j < jump {
            last_letter = 'm';
            count_disctinct = 0;
            i = j;
            while i < code.len() {
                let buff = code.as_bytes();
                if buff[i] as char != last_letter && buff[i] as char != '?'{
                    count_disctinct += 1;
                    last_letter = buff[i] as char;
                }
                if count_disctinct > 1{
                    break;
                }
                i += jump;
            }
            if count_disctinct > 1{
                break;
            }
            j += 1;
        }
        if count_disctinct <= 1{
            break;
        }
        jump += 1;
    }

    return jump as i32;
}