use std::fmt::Debug;
use std::hint::black_box;

pub struct Generic<T>(pub T);

// Long bodies, called twice per crate, so that they aren't inlined into their callers.
impl<T: Debug> Generic<T> {
    pub fn sync_method(&self) {
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
    }

    pub async fn async_method(&self) {
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
        black_box(format!("{:?}", self.0));
    }
}
