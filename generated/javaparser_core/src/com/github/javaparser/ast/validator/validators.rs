use crate::com::github::javaparser::ast::validator::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// A validator that will call a collection of validators.
pub struct Validators {
	validators: List = ArrayList::new(),
}

impl Validators {
	pub fn new(validators: &[Validator]) -> Validators {
		let mut self_ = Validators {
			..
		};

		self_.validators.addAll(&Arrays::asList(validators));
		self_
	}

	pub fn get_validators(&self) -> List {
		return self.validators;
	}

	pub fn remove(&self, validator: &Validator) -> Validators {
		if !self.validators.remove(validator) {
			return Err(AssertionError::new("Trying to remove a validator that isn't there."));
		}
		return self;
	}

	pub fn replace(&self, old_validator: &Validator, new_validator: &Validator) -> Validators {
		self.remove(old_validator)?;
		self.add(new_validator);
		return self;
	}

	pub fn add(&self, new_validator: &Validator) -> Validators {
		self.validators.add(new_validator);
		return self;
	}

	pub fn accept(&self, node: &Node, problem_reporter: &ProblemReporter) {
		self.validators.forEach(|v| v.accept(node, problem_reporter));
	}
}

impl Validator for Validators {}

impl TypedValidator for Validators {}

impl java::util::function::BiConsumer for Validators {}