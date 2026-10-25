pub trait Resolvable<T> {
	fn resolve(&self) -> T;
}