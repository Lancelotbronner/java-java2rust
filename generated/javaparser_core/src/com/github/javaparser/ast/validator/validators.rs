use crate::com::github::javaparser::ast::node::Node;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// A validator that will call a collection of validators.
pub struct Validators {
	validators: java::util::List = ArrayList::new(),
}

impl Validators {
	pub fn new(validators: &[crate::com::github::javaparser::ast::validator::validator::Validator]) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		let mut self_ = Validators {
			..
		};

		self_.validators.addAll(&Arrays::asList(validators));
		self_
	}

	pub fn get_validators(&self) -> java::util::List {
		return self.validators;
	}

	pub fn remove(&self, validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		if !self.validators.remove(validator) {
			return Err(AssertionError::new("Trying to remove a validator that isn't there."));
		}
		return self;
	}

	pub fn replace(&self, old_validator: &crate::com::github::javaparser::ast::validator::validator::Validator, new_validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		self.remove(old_validator)?;
		self.add(new_validator);
		return self;
	}

	pub fn add(&self, new_validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		self.validators.add(new_validator);
		return self;
	}

	pub fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		self.validators.forEach(|v| v.accept(node, problem_reporter));
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Validators {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Validators {}

impl java::util::function::BiConsumer for Validators {}