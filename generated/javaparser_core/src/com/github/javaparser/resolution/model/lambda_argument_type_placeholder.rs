use crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::Optional;

/// Placeholder used to represent a lambda argument type while it is being
/// calculated.
/// @author Federico Tomassetti
pub struct LambdaArgumentTypePlaceholder {
	pos: i32,
	parameter_count: java::util::Optional,
	body_block_has_explicit_non_void_return: java::util::Optional,
	method: crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference,
}

impl LambdaArgumentTypePlaceholder {
	pub fn new(pos: i32) -> crate::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder {
		let mut self_ = LambdaArgumentTypePlaceholder {
			pos: 0,
			parameter_count: null,
			body_block_has_explicit_non_void_return: null,
			method: null,
		};

		self_.pos = pos;
		self_.parameterCount = Optional::empty();
		self_.bodyBlockHasExplicitNonVoidReturn = Optional::empty();
		self_
	}

	pub fn new(pos: i32, parameter_count: i32, body_block_has_explicit_non_void_return: &java::util::Optional) -> crate::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder {
		let mut self_ = LambdaArgumentTypePlaceholder {
			pos: 0,
			parameter_count: null,
			body_block_has_explicit_non_void_return: null,
			method: null,
		};

		self_.pos = pos;
		self_.parameterCount = Optional::of(parameter_count);
		self_.bodyBlockHasExplicitNonVoidReturn = body_block_has_explicit_non_void_return;
		self_
	}

	pub fn get_parameter_count(&self) -> java::util::Optional {
		return self.parameter_count;
	}

	pub fn body_block_has_explicit_non_void_return(&self) -> java::util::Optional {
		return self.body_block_has_explicit_non_void_return;
	}

	pub fn is_array(&self) -> bool {
		return false;
	}

	pub fn is_reference_type(&self) -> bool {
		return false;
	}

	pub fn describe(&self) -> java::lang::String {
		return Err(UnsupportedOperationException::new());
	}

	pub fn is_type_variable(&self) -> bool {
		return false;
	}

	pub fn set_method(&mut self, method: &crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference) {
		self.method = method;
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return Err(UnsupportedOperationException::new());
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for LambdaArgumentTypePlaceholder {}