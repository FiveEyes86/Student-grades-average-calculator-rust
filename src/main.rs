use std::io;


#[derive(Debug)]
struct Student {
    name: String,
    grades: [f64; 3]
}


fn main() {
    let mut student = Student{
        name: String::new(),
        grades: [0.0, 0.0, 0.0]
    };

    println!("Write student name");
    match io::stdin().read_line(&mut student.name) {
        Ok(_) => {student.name = student.name.trim().to_owned();},
        Err(e) => {println!("Error: {}", e)}
    }

    for grade in  student.grades.iter_mut() {
        *grade = read_input();
    }

    let average = calculate_average(&student.grades);

    println!("{}'s average grade is: {}", student.name, average);
    print_student(&student);
}


fn read_input() -> f64 {
    let mut value = String::new();
    println!("Enter the number");
    io::stdin().read_line(&mut value).expect("Failed to read line");
    value.trim().parse().expect("Invalid number")
}


fn calculate_average(grades: &[f64; 3]) -> f64 {
    let sum: f64 = grades.iter().sum();
    sum / grades.len() as f64
}


fn print_student(student: &Student) {
    println!("Student name: {}", student.name);
    println!("Student grades: {:?}", student.grades)
}
