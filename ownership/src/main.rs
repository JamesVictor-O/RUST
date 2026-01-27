fn main() {
     let name = String::from("James");

     let myName = take_ownership(name.clone());
     let secondname = give_ownership();

     let  len = calculate_length(&myName);

    let string_ref= take_string_ref(&name);

    let str_ref= take_str(&name);
    let str_ref2 = take_str("james");

}

fn take_ownership(s: String) -> String{
    s.to_string()
}


fn give_ownership() -> String{

    let some_string = String::from("victor");
     
     some_string
     
}

fn calculate_length(s: &String) -> usize{
    let length = s.len();

    length
}

fn take_string_ref(s: &String){
    println!("{}", s)
}

fn take_str(s: &str){
    println!("{}", s)
}

fn dangling_ref(){
    let r;
    {
        let x = 5 ;
        x
    };

    println!("{}", r);
}