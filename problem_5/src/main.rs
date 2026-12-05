use std::collections::HashSet;
use std::io::Read;
use std::path::Path;
use std::fs::File;

fn main() {
    unsafe { backtrace_on_stack_overflow::enable() };
    let input_path: &Path = Path::new("input.txt");
    let mut fs: File = File::open(input_path).unwrap();

    let mut buff: Vec<u8> = Vec::new();
    if let Err(_) = fs.read_to_end(&mut buff){
        return;
    };
    
    let binding: String = String::from_utf8(buff).unwrap().replace("[", "").replace("]", "");
    let operations: Vec<&str> = binding.split(' ').collect();

    let mut starters: Vec<&str> = Vec::new();
    for operation in &operations{
        if operation.chars().next().unwrap().is_ascii_digit(){
            if operation.contains("->") && !operation.starts_with('0'){
                continue;
            }
            starters.push(operation);
        }

    }

    let mut results: HashSet<i32> = HashSet::new();
    for starter in starters {
        let start: i32;
        if starter.contains("->"){
            start = starter.split("->").last().unwrap().parse::<i32>().unwrap();
        }else {
            start = starter.parse::<i32>().unwrap();
        }
        results.insert(start);
        
        let mut i: usize = 0;

        while i < operations.len() {
            recursive_operations(&operations, i, start, &mut results);
            i += 1;
        }
    }

    let sum_results: i32 = results.iter().sum();
    println!("result part 1: {}", sum_results);

}


fn recursive_operations(operations: &Vec<&str>,operaion_index: usize, current_num: i32,results: &mut HashSet<i32>){
    let result: i32 = do_operation(operations[operaion_index], current_num);
    if result == current_num || !results.insert(result){
        return;
    }

    for i in 0..operations.len(){
        recursive_operations(operations, i, result, results);
    }

    return;
}


fn do_operation(operation: &str, current_num: i32) -> i32{
    let result: i32;
    if operation.starts_with("*"){
        let mult_num: i32 = operation.split("*").last().unwrap().parse::<i32>().unwrap();

        result = current_num * mult_num;
    }else if operation.starts_with("/") {
        let div_num: i32 = operation.split("/").last().unwrap().parse::<i32>().unwrap();
        result = current_num / div_num;
    }else if operation.starts_with("bksp") {
        result = current_num / 10;
    }else if operation.starts_with("oct") {
        let mut oct_num: i32 = 0;
        let mut aux_num: i32 = current_num;
        let mut i: i32 = 1;
        while aux_num != 0 {
            oct_num += (aux_num % 8)*i;
            i *= 10;
            aux_num /= 8;
        }
        result = oct_num;
    }else if operation.contains("->"){
        let mut str_num: String = current_num.to_string();
        let from_num: &str  = operation.split("->").next().unwrap();
        let to_num: &str  = operation.split("->").last().unwrap();
        str_num = str_num.replace(from_num, to_num);

        result = str_num.parse::<i32>().unwrap();
    }else {
        let base: i32 = 10;
        result = current_num*(base.pow(operation.len() as u32)) + operation.parse::<i32>().unwrap();
    }

    if result > 9999{
        return current_num;
    }
    return result;
}