fn main(){
    let b:f32 = flt1();
    flt2(b);
}

fn flt1 ()->f32{
    let b:f32 = 25.40;
    b
}

fn flt2(b: f32){
    let b_:f32= 49.34;
    println!("{}",b+b_);
}