/*  println!("enter number");
let mut num1=String::new();
io::stdin().read_line(&mut num1).err();
let mut num2=String::new();
println!("enter second number");
io::stdin().read_line(&mut num2).err();
let num1:i32=num1.trim().parse().expect("failed parsing");
let num2:i32=num2.trim().parse().expect("failed parsing");
let sum=num1+num2;
println!("the sum is {sum}")*/

/*const MY_POINTS:i32=100;

let mut points=String::new();

println!("How many points do you have ?");
io::stdin().read_line(&mut points).err();
let points:i32=points.trim().parse().expect("failed to parse");

if MY_POINTS>points{
println!("i won i beat you with {} points",MY_POINTS-points)
}
else if MY_POINTS<points {
    println!("i lost you beat me with {} points",points-MY_POINTS)
}
else {
    println!("its a draw");
}



loop{
    let mut number=String::new();
    println!("Enter a number to check if its even");
    io::stdin().read_line(&mut number).err();
let number:i32=number.trim().parse().expect("failed to parse string to number");

    if number%2==0{
        println!("The number is divisible")
    }
    else {
        println!("its not divisible")
    }
}
println!("whats your choice y or n");
let mut input=String::new();
io::stdin().read_line(&mut input).err();
let input=input.trim().to_uppercase();

if input=="Y".to_string(){
println!("agreed")
}
else if input=="N".to_string(){
    println!("not agreed")
}
else {
    println!("please select \"Y\" or \"N\" ");
}
println!("select the money you want to convert \n\"sh:\"if you want shillings to dollar \n \"$:\"if you want dollars to shillings");
let mut money=String::new();
io::stdin().read_line(&mut money).err();
money=money.trim().to_lowercase();
println!("Enter the amount you want to convert");
let mut amount=String::new();
io::stdin().read_line(&mut amount).err();
let amount:i32=amount.trim().parse().expect("failed to parse string to int");

if money=="sh"{
    println!("Currency in ${}",amount/121)

}
else if money=="$" {
    println!("Currency in Kes{}",amount*121)
}
else {
    println!("invalid input please input \"sh:\" or \"$:\"")
}
let array=[50,50,50];
for x in array{
   x+x;

}

let z="hello".to_string();
let b=z.chars();
let b=b[0];
println!("{b:?}")
let mut name:Vec<String> =args().collect();
if name.len()<3{
    
    return;

}
println!("{:?}",&name[1..]);
let mut sum=0;
let mut largest=0;
for items in &mut name[1..]{
let parsed:i32=items.parse().expect("failed to parse {items:?} to int");
if parsed>=largest{
    largest=parsed;
}
sum+=parsed;

}
println!("The sum for you arrays is {:?}",sum);
println!("The largest number in your array is {:?}",largest)

let people=["ben","John","simon","ronald","mugithi"];
let number=["072345526","09-7827278-8928","088-836637-99","07383878","08-3773-367"];
for (i,p) in people.iter().enumerate(){
    if *p=="ben"{
        return println!("number for ben is {}",number[i]);
}

}
println!("Not found");
fn lower_case(upper:&str)->String{
let bytes=upper.as_bytes();
let mut lowercase=String::new();
for i in bytes{
if *i>=65_u8||*i<=90_u8{
    lowercase.push(*i as char);

}
else {
  let lower=i+32;
     lowercase.push(lower as char);

}

}
lowercase
}
println!("{}",lower_case("BEnja"));
fn lower_case(upper:&str)->String{
let bytes=upper.as_bytes();
let mut lowercase=String::new();
for i in bytes{
if *i>=65_u8&&*i<=90_u8{
     let lower=i+32;
    lowercase.push(lower as char);

}
else {
 
     lowercase.push(*i as char);

}

}
lowercase
}
println!("{}",lower_case("BEnja"));
 let person1=Person{
        name:"Ben".to_string(),
        number:"04543-7654".to_string()
    };
    let person2=Person{
        name:"Musembi".to_string(),
        number:"90474-46447".to_string()
    };
    let person3=Person{
        name:"Simon".to_string(),
        number:"9987-5566".to_string()
    };
   
   let people=[person1,person2,person3];

   for i in people{
    if i.name=="Benja".to_string(){
       return println!("found\n {} and his number is {}",i.name,i.number)
    }
   }
println!("Name not found")

 let unsorted=[0,5,6,9,8,4,3,1,2,7];
   let mut default=0;
   let mut sorted:Vec<i32>=vec![];

   
   for n in unsorted{
    if n>=default{
        default=n;
        sorted.push(n);
        
    }
   }
   println!("{:?}",sorted)
   olog
   on2
   omega b(log2)
   /*let x = 42;
    println!("The memory address of x is: {:p}", &x);
    let mut input1=String::new();
std::io::stdin().read_line(&mut input1).expect("failed to get input");
let mut input2=String::new();
std::io::stdin().read_line(&mut input2).expect("failed to get input");

if input1==input2{
   return println!("Same input")
}
println!("different input")

fn compare(a: String, b: String) -> bool {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();

    // If lengths differ, they can't be equal
    if a_bytes.len() != b_bytes.len() {
        return false;
    }

    // Check if every character matches at the same index
    for i in 0..a_bytes.len() {
        if a_bytes[i] != b_bytes[i] {
            return false; // Found a difference, so they aren't equal
        }
    }

    true // If we got here, they are identical
}
   use std::mem;

fn main() {
    let x: i32 = 42;
    let name = "John".to_string();

    // 1. Checking the size of a type
    println!("An i32 takes up {} bytes", mem::size_of::<i32>());

    // 2. Checking the size of a variable
    println!("The variable 'x' takes up {} bytes", mem::size_of_val(&x));
    
    // 3. The "String" surprise
    println!("The variable 'name' takes up {} bytes", mem::size_of_val(&name));
}
*/*/

