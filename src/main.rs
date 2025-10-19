use std::io;

fn main() {
    // Smart Energy Company Billing Calculator
    println!("Welcome to Smart Energy Company (SEC) Billing System!");
    println!("Enter your electricity usage in kWh:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");

    let usage: i32 = input.trim().parse().expect("Please enter a valid number");

    let rate: i32;

    
    if usage > 200 {
        rate = 30;
    } else if usage > 100 {
        rate = 25;
    } else {
        rate = 20;
    }

    let total_bill = usage * rate;

    
    println!("Energy Consumption: {} kWh", usage);
    println!("Rate per kWh: ₦{}", rate);
    println!("Total Bill: ₦{}", total_bill);
}