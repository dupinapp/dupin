pub trait Request {
    type Output;
}

pub trait Handler<R: Request> {
    fn handle(&self, request: R) -> R::Output;
}

impl<R: Request, F: Fn(R) -> R::Output> Handler<R> for F {
    fn handle(&self, request: R) -> R::Output {
        self(request)
    }
}
