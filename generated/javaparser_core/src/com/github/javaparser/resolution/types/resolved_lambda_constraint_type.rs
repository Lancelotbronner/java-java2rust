use crate::com::github::javaparser::resolution::types::*;
use java::lang::*;

pub struct ResolvedLambdaConstraintType {
	bound: ResolvedType,
}

impl ResolvedLambdaConstraintType {
	fn new(bound: &ResolvedType) -> ResolvedLambdaConstraintType {
		let mut self_ = ResolvedLambdaConstraintType {
			bound: null,
		};

		self_.bound = bound;
		self_
	}

	pub fn describe(&self) -> String {
		return "? super " + self.bound.describe();
	}

	pub fn get_bound(&self) -> ResolvedType {
		return self.bound;
	}

	pub fn is_constraint(&self) -> bool {
		return true;
	}

	pub fn as_constraint_type(&self) -> ResolvedLambdaConstraintType {
		return self;
	}

	pub fn bound(bound: &ResolvedType) -> ResolvedLambdaConstraintType {
		return ResolvedLambdaConstraintType::new(bound);
	}

	pub fn is_assignable_by(&self, other: &ResolvedType) -> bool {
		return self.bound.is_assignable_by(other);
	}

	pub fn to_string(&self) -> String {
		return "LambdaConstraintType{" + "bound=" + self.bound + '}';
	}
}

impl ResolvedType for ResolvedLambdaConstraintType {}