pub trait Guardable<T> {
    fn into_option(self) -> Option<T>;
}

impl<T> Guardable<T> for Option<T> {
    fn into_option(self) -> Option<T> {
        self
    }
}

impl<T, E> Guardable<T> for Result<T, E> {
    fn into_option(self) -> Option<T> {
        self.ok()
    }
}
