pub struct ResolvedLambdaConstraintType {
	bound: crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl ResolvedLambdaConstraintType {
	fn new(bound: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_lambda_constraint_type::ResolvedLambdaConstraintType {
		let mut self_ = ResolvedLambdaConstraintType {
			bound: null,
		};

		self_.bound = bound;
		self_
	}

	pub fn describe(&self) -> java::lang::String {
		return "? super " + self.bound.describe();
	}

	pub fn get_bound(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.bound;
	}

	pub fn is_constraint(&self) -> bool {
		return true;
	}

	pub fn as_constraint_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_lambda_constraint_type::ResolvedLambdaConstraintType {
		return self;
	}

	pub fn bound(bound: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_lambda_constraint_type::ResolvedLambdaConstraintType {
		return ResolvedLambdaConstraintType::new(bound);
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return self.bound.is_assignable_by(other);
	}

	pub fn to_string(&self) -> java::lang::String {
		return "LambdaConstraintType{" + "bound=" + self.bound + '}';
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for ResolvedLambdaConstraintType {}