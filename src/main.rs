// fn main() {
//     let mut age = 25;
//     println!("Age: {}", age);
//     age = 26;
//     println!("Age: {}", age);
// }
// fn main(){
//     let age:i32 = 25;
//     println!("Age: {}", age);
//     let height:f64 = 1.85;
//     println!("Height: {}", height);
//     let is_student:bool = true;
//     println!("Is Student: {}", is_student);
//     let name: String = String::from("Tanvir");
//     println!("Name: {}", name);
//     let grade:char = 'A';
//     println!("Grade: {}", grade);
// }

// fn main(){
//     let a = 20;
//     let b = 10;

//     println!("a + b = {}", a + b);
//     println!("a - b = {}", a - b);
//     println!("a * b = {}", a * b);
//     println!("a / b = {}", a / b);
//     println!("a % b = {}", a % b);
// }

// fn main(){
//     let name = String::from("Tanvir");
//     println!("Name: {}", name);
//     let age = 25;
//     println!("Age: {}", age);
//     let university = String::from("University of Bangladesh");
//     println!("University: {}", university);
//     let department = String::from("Computer Science and Engineering");
//     println!("Department: {}", department);
//     let cgpa = 3.8;
//     println!("CGPA: {}", cgpa);
// }

// fn main(){
//     let mut balance = 1000;
//     println!("Balance: {}", balance);
//     balance = balance + 500;
//     println!("Balance update: {}", balance);
//     balance = balance - 200;
//     println!("Balance update: {}", balance);
// }

// fn main(){
//     let number = "100";
//     println!("Number: {}", number);
//     let number:i32 = number.parse().expect("input is not a number");
//     println!("Number: {}", number);
// }
// const MAX_MARK:i32 = 100;
// fn main(){
//     let student_name = String::from("Tanvir");
//     let mut mark = 60;
//     println!("=========== Student Information ===========");
//     println!("Name: {}", student_name);
//     println!("Mark: {}", mark);

//     mark = mark + 10;
//     println!("Mark update: {}", mark);
//     let percentage = (mark as f64) / (MAX_MARK as f64) * 100.0;
//     println!("Percentage: {:.2}%", percentage);
// }

// Project: Simple Bank Balance System
// 1. account_holder নামে একটি Variable তৈরি করবে।
// 2. balance নামে Mutable Variable তৈরি করবে।
// 3. BANK_NAME নামে একটি Constant তৈরি করবে।
// 4. Initial Balance দেখাবে।
// 5. Balance-এ 500 যোগ করবে।
// 6. Balance থেকে 200 বাদ দেবে।
// 7. Final Balance দেখাবে।

// fn main(){
//     println!("===== BANK ACCOUNT =====");
//     let account_holder = String::from("Tanvir");
//     println!("Account Holder: {}", account_holder);
//     let bank_name = String::from("Bank of Bangladesh");
//     println!("Bank Name: {}", bank_name);
//     let mut balance = 1000;
//     println!("Initial Balance: {}", balance);
//     balance = balance + 500;
//     println!("Balance update: {}", balance);
//     balance = balance - 200;
//     println!("Final Balance: {}", balance);
// }


// fn main() {
//     let grade: char = 'A';
//     let letter: char = 'T';
//     let bangla: char = 'ক';
//     let chinese: char = '中';
//     let emoji: char = '😊';

//     println!("Grade: {}", grade);
//     println!("Letter: {}", letter);
//     println!("Bangla: {}", bangla);
//     println!("Chinese: {}", chinese);
//     println!("Emoji: {}", emoji);
// }
// মনে রাখবে:
// - char লিখতে Single Quote ' ' ব্যবহার করতে হয়।
// - String লিখতে Double Quote " " ব্যবহার করতে হয়।
// fn main(){
//     let mut name = String::from("Tanvir");
//     println!("Name: {}", name);
//     name.push_str(" Khan");
//     println!("updated Name: {}", name);
// }

// fn main() {
//     let name: &str = "Tanvir";
//     let country: &str = "Bangladesh";

//     println!("Name: {}", name);
//     println!("Country: {}", country);
// }

// সহজ উদাহরণ : 
// String

// নিজের একটি খাতা আছে। তুমি চাইলে তাতে নতুন লেখা যোগ করতে পারো।

// &str

// অন্যের খাতার লেখা শুধু দেখতে পারছ। নিজে সেই Text পরিবর্তন করতে পারছ না।
// Tuple
// Array
// Vector
// fn main(){
//     let marks:[i32;4] = [80,90,75,95];
//     println!("Marks: {:?}", marks);
//     println!("Total Elements: {}", marks.len());
// }
fn main(){
    let marks = [80,90,75,95];
    for (mark,index) in marks.iter().enumerate(){
        println!("Mark {}: {}", index+1, mark);
    }
}