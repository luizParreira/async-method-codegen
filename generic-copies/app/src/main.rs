use std::pin::pin;
use std::task::{Context, Waker};

fn main() {
    two::S::call_sync();
    three::S::call_sync();

    let future = pin!(async {
        two::S::call_async().await;
        three::S::call_async().await;
    });
    let mut cx = Context::from_waker(Waker::noop());
    assert!(future.poll(&mut cx).is_ready());
}
