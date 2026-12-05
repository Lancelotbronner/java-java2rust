use crate::com::github::javaparser::resolution::*;

pub trait Resolvable<T> {
	fn resolve(&self) -> T;
}