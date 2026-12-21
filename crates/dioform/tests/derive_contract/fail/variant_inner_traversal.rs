#![allow(dead_code)]

use dioform::{FieldPath, Form};

#[derive(Form)]
struct CheckoutForm {
    payment: Payment,
}

enum Payment {
    Card { card_number: String },
    Cash,
}

fn main() {
    let payment = CheckoutForm::fields().payment();
    let _: FieldPath<CheckoutForm, String> = payment.card_number();
}
