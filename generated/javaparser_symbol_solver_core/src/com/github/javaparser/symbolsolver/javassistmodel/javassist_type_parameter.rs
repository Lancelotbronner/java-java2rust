use crate::com::github::javaparser::symbolsolver::javassistmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use java::util::ArrayList;
use java::util::List;
use java::util::Objects;
use java::util::Optional;
// use javassist::bytecode::SignatureAttribute;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistTypeParameter {
	wrapped: /* Java */ SignatureAttribute.TypeParameter,
	type_solver: TypeSolver,
	container: ResolvedTypeParametrizable,
}

impl JavassistTypeParameter {
	pub fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<ResolvedTypeParameterDeclaration>(o)) {
			return false;
		}
		let that: ResolvedTypeParameterDeclaration = o as ResolvedTypeParameterDeclaration;
		if !self.get_qualified_name().equals(&that.get_qualified_name()) {
			return false;
		}
		if self.declared_on_type() == that.declared_on_type() {
			return true;
		}
		// TODO check bounds
		return self.declared_on_method() == that.declared_on_method();
	}

	pub fn hash_code(&self) -> i32 {
		return Objects::hash(&self.get_qualified_name(), &self.declared_on_type(), &self.declared_on_method());
	}

	pub fn to_string(&self) -> String {
		return "JavassistTypeParameter{" + self.wrapped.get_name() + '}';
	}

	pub fn get_name(&self) -> String {
		return self.wrapped.get_name();
	}

	pub fn get_container_qualified_name(&self) -> String {
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(self.container) {
			return (self.container as ResolvedReferenceTypeDeclaration).get_qualified_name();
		}
		if java::lang::instance_of::<ResolvedMethodLikeDeclaration>(self.container) {
			return (self.container as ResolvedMethodLikeDeclaration).get_qualified_name();
		}
		return Err(UnsupportedOperationException::new());
	}

	pub fn get_container_id(&self) -> String {
		return self.get_container_qualified_name()?;
	}

	pub fn get_container(&self) -> ResolvedTypeParametrizable {
		return self.container;
	}

	pub fn get_bounds(&self) -> List {
		let bounds: List = ArrayList::new();
		let class_bound: SignatureAttribute.ObjectType = self.wrapped.get_class_bound();
		if class_bound != null {
			bounds.add(&Bound::extends_bound(&JavassistUtils::signature_type_to_type(class_bound, self.type_solver, &self.get_container())));
		}
		for ot in self.wrapped.get_interface_bound() {
			bounds.add(&Bound::extends_bound(&JavassistUtils::signature_type_to_type(ot, self.type_solver, &self.get_container())));
		}
		return bounds;
	}

	pub fn container_type(&self) -> Optional {
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(self.container) {
			return Optional::of(self.container as ResolvedReferenceTypeDeclaration);
		}
		return Optional::empty();
	}

	pub fn object(&self) -> ResolvedReferenceType {
		return ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?);
	}
}

impl ResolvedTypeParameterDeclaration for JavassistTypeParameter {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavassistTypeParameter {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistTypeParameter {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistTypeParameter {}