use std::pin::pin;
use std::task::{Context, Poll};

pub fn call_function(cx: &mut Context<'_>) -> Poll<u32> {
    pin!(defines::function()).poll(cx)
}

pub fn call_method(cx: &mut Context<'_>) -> Poll<u32> {
    pin!(defines::S::method()).poll(cx)
}
