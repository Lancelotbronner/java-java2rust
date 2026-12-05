use crate::com::github::javaparser::symbolsolver::resolution::typeinference::*;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub struct Substitution {
	type_parameter_declarations: List,
	types: List,
}

impl Substitution {
	pub fn empty() -> Substitution {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::substitution::EMPTY;
	}

	pub fn with_pair(&self, type_parameter_declaration: &ResolvedTypeParameterDeclaration, r#type: &ResolvedType) -> Substitution {
		let new_instance: Substitution = Substitution::new();
		new_instance.typeParameterDeclarations.addAll(self.typeParameterDeclarations);
		new_instance.types.addAll(self.types);
		new_instance.typeParameterDeclarations.add(type_parameter_declaration);
		new_instance.types.add(r#type);
		return new_instance;
	}

	fn new() -> Substitution {
		let mut self_ = Substitution {
			type_parameter_declarations: null,
			types: null,
		};

		self_.typeParameterDeclarations = LinkedList::new();
		self_.types = LinkedList::new();
		self_
	}

	pub fn apply(&self, original_type: &ResolvedType) -> ResolvedType {
		let mut result: ResolvedType = original_type;
		for i in 0..self.type_parameter_declarations.size() {
			result = result.replace_type_variables(&self.type_parameter_declarations.get(i), &self.types.get(i));
		}
		return result;
	}
}

static EMPTY: Substitution = Substitution::new();