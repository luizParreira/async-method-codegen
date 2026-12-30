use std::hint::black_box;

#[inline(never)]
pub async fn function() -> u32 {
    black_box(1)
}

pub struct S;

impl S {
    #[inline(never)]
    pub async fn method() -> u32 {
        black_box(2)
    }
}
