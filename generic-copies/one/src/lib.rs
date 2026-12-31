use generic::Generic;

pub struct S;

impl S {
    #[inline(never)]
    pub fn call_sync() {
        Generic(1).sync_method();
        Generic(2).sync_method();
    }

    #[inline(never)]
    pub async fn call_async() {
        Generic(1).async_method().await;
        Generic(2).async_method().await;
    }
}
