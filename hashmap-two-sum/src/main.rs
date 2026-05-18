fn main(){
   let array=[1,2,3,4,5,6,7,9,10,11,12,13,14,15,16,17,66,77,98,250];
   let two=two_sum(&array,267);
   println!("{two:?}")
}
use std::collections::HashMap;
fn two_sum(arr:&[i32],target:i32)->Option<(i32,i32)>{
let mut hash=HashMap::new();
//starting point
let len=arr.len();
//starting loop andam looping through index not the array
//we dont add ..= because we dont want the last digit to be included arrays start at 0 not 1
for v in 0..len{
   //check the current item being checked in the array
   let current=arr[v];
   //check for remainder
   let remainder=target-current;
   //here we check  does the value in remainder which 
   //maybe was added to the hashmap together with its index exist in the hasmap
   if let Some(&index) =hash.get(&remainder)  {
      //if it does we return the two values 
      //The first is the needed remainder which is index but index is an index we want the number so we get it from the array
      //The second number is the current number whichled to it matching the remainder which is current
       return Some((arr[index],current));
   }
   else {
       //but what if it doesnt exist 
       //we add the number we just checked
       //and its index which is v remeber we are looping with the index not inside the array
       hash.insert(current, v);
   }
}
println!("number not found");
None
}
