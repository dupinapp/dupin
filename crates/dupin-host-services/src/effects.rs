pub trait Effect {
    type Output;
}

pub trait Handler<R: Effect> {
    fn handle(&self, effect: R) -> R::Output;
}

impl<R, F> Handler<R> for F
where
    R: Effect,
    F: Fn(R) -> R::Output,
{
    fn handle(&self, effect: R) -> R::Output {
        self(effect)
    }
}
