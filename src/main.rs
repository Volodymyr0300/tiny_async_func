extern crate trpl;
use std::time::Duration;
use trpl::Either;

async fn compute_short() -> i32 {
    trpl::sleep(Duration::from_secs(1)).await;
    42
}

async fn compute_long() -> i32 {
    trpl::sleep(Duration::from_secs(3)).await;
    99
}

fn main() {
    trpl::run(async {
        // call a simple async fn and await its result
        let value = compute_short().await;
        println!("compute_short returned: {}", value); // expect 42

        // race compute_long against a timeout of 2 seconds
        match trpl::race(compute_long(), trpl::sleep(Duration::from_secs(2))).await {
            Either::Left(result) => println!("long finished first with {}", result),
            Either::Right(()) => println!("Timed out after 2 seconds"),
        }

        // Bonus race compute_short vs 2s timer => compute_short finished first
        match trpl::race(compute_short(), trpl::sleep(Duration::from_secs(2))).await {
            Either::Left(result) => println!("Short finished first with {}", result),
            Either::Right(()) => println!("Short timed out (unexpected)"),
        }
    });
}
