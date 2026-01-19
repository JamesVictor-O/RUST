type StringLitra<'a> = &'a str;
type Meter= i32;


/*
Declare a `season` variable set to a string with
your favorite season. Provide an explicit type annotation.
The type of a string is a `&str`. We'll discuss what
the & symbol means later in the course.
 
Declare a `points_scored` variable set to 28.
Provide an explicit type annotation. The type of
an integer is `i32`.
 
It's time to update the team's score. Declare the
`points_scored` variable to be mutable. Set its
new value to 35.
 
Declare a `TOUCHDOWN_POINTS` constant at the file
level set to the value 6.
 
Declare a `event_time` variable set to a string of
"06:00".
 
Use variable shadowing to redeclare `event_time` set
to a integer of 6.
 
Use interpolation to print out all of the
declared variables and constants in a println! call.
Practice using direct interpolation {value}, sequential
arguments ( {} ), and numeric arguments ( {0} ).
 
Declare a `favorite_beverage` variable set to a string
of your favorite drink. Use an underscore to silence
the compiler warning about the variable being unused.
 
Remove the underscore. Provide a compiler directive
to silence the compiler warning about the variable
being unused.
*/
#[allow(unused_variables)]
const TOUCHDOWN_POINTS:Meter = 6;

fn main(){
   let season:StringLitra ="Merch";
   let mut points_scored:Meter = 23;
   points_scored = 35;

   let event_time = "06:00";
   let event_time = 6;

   println!("This {season}, {points_scored} where scored at {event_time} ");

   let favorite_beverage:StringLitra = "orange";

   let value :i32 = -15;
   println!("{}", value.abs());


   let empty_space = "   My content ";
   
   println!("{}", empty_space.trim())
}


function