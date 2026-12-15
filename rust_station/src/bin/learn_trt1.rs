
trait Animal{
    fn idade(&self) -> i32;
    fn nome(&self)-> String;

    fn especie(&self)->String;
    fn apresenta(&self){
        println!("Esse aqui é o {}, ele tem {} anos aqui no zoologico.",self.nome(),self.idade())
    }


}

struct Dog{
idade: i32,
nome:String,
especie:String
}

impl Animal for Dog{
    fn idade(&self) -> i32 {
        todo!()
    }
    fn nome(&self) -> String {
        todo!()
    }
    fn especie(&self) -> String {
        todo!()
    }
}

fn main(){

}
