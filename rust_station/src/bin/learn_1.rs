fn nb1() -> i32{
   let a: i32 = 20;
   a
}

fn nb2(a: i32){
    let b: i32 = 40;
    println!("{}", a+b);
}

fn main(){
    let a = nb1();
    nb2(a);
}