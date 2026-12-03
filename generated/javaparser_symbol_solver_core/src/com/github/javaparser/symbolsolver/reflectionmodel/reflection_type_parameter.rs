use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use java::lang::reflect::Constructor;
use java::lang::reflect::GenericDeclaration;
use java::lang::reflect::Method;
use java::lang::reflect::TypeVariable;
use java::util::Arrays;
use java::util::List;
use java::util::Optional;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct ReflectionTypeParameter {
	type_variable: java::lang::reflect::TypeVariable,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	container: javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable,
}

impl ReflectionTypeParameter {
	pub fn new(type_variable: &java::lang::reflect::TypeVariable, declared_on_class: bool, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_type_parameter::ReflectionTypeParameter {
		let mut self_ = ReflectionTypeParameter {
			type_variable: null,
			type_solver: null,
			container: null,
		};

		let generic_declaration: GenericDeclaration = type_variable.getGenericDeclaration();
		if java::lang::instance_of::<Class>(generic_declaration) {
			self_.container = ReflectionFactory::type_declaration_for(generic_declaration as Class, type_solver)?;
		} else if java::lang::instance_of::<Method>(generic_declaration) {
			self_.container = ReflectionMethodDeclaration::new(generic_declaration as Method, type_solver);
		} else if java::lang::instance_of::<Constructor>(generic_declaration) {
			self_.container = ReflectionConstructorDeclaration::new(generic_declaration as Constructor, type_solver);
		}
		self_.typeVariable = type_variable;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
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
		let mut result: i32 = self.type_variable.hashCode();
		result = 31 * result + self.container.hashCode();
		return result;
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.type_variable.getName();
	}

	pub fn get_container_qualified_name(&self) -> java::lang::String {
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(self.container) {
			return (self.container as ResolvedReferenceTypeDeclaration).get_qualified_name();
		}
		return (self.container as ResolvedMethodLikeDeclaration).get_qualified_signature();
	}

	pub fn get_container_id(&self) -> java::lang::String {
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(self.container) {
			return (self.container as ResolvedReferenceTypeDeclaration).get_id();
		}
		return (self.container as ResolvedMethodLikeDeclaration).get_qualified_signature();
	}

	pub fn get_container(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable {
		return self.container;
	}

	pub fn get_bounds(&self) -> java::util::List {
		return Arrays::stream(&self.type_variable.getBounds()).map(|ref_b| Bound::extends_bound(&ReflectionFactory::type_usage_for(ref_b, self.type_solver)?)).collect(&Collectors::toList());
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.getClass().getSimpleName() + "{" + "typeVariable=" + self.type_variable + '}';
	}

	pub fn container_type(&self) -> java::util::Optional {
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(self.container) {
			return Optional::of(self.container as ResolvedReferenceTypeDeclaration);
		}
		return Optional::empty();
	}

	pub fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration for ReflectionTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for ReflectionTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionTypeParameter {}