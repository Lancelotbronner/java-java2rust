use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::null_type::NullType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::annotation::Annotation;
use java::lang::reflect::Field;
use java::lang::reflect::ParameterizedType;
use java::lang::reflect::TypeVariable;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
struct ReflectionClassAdapter {
	clazz: java::lang::Class,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	type_declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
}

impl ReflectionClassAdapter {
	pub fn new(clazz: &java::lang::Class, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_class_adapter::ReflectionClassAdapter {
		let mut self_ = ReflectionClassAdapter {
			clazz: null,
			type_solver: null,
			type_declaration: null,
		};

		self_.clazz = clazz;
		self_.typeSolver = type_solver;
		self_.typeDeclaration = type_declaration;
		self_
	}

	pub fn get_super_class(&self) -> java::util::Optional {
		if self.clazz.getGenericSuperclass() == null {
			// There isn't a super class (e.g. when this refers to java.lang.Object)
			return Optional::empty();
		}
		let super_type: Type = self.clazz.getGenericSuperclass();
		if java::lang::instance_of::<ParameterizedType>(super_type) {
			let parameterized_type: ParameterizedType = super_type as ParameterizedType;
			let type_parameters: List = Arrays::stream(&parameterized_type.getActualTypeArguments()).map(|t| ReflectionFactory::type_usage_for(t, self.type_solver)?).collect(&Collectors::toList());
			return Optional::of(ReferenceTypeImpl::new(ReflectionClassDeclaration::new(&self.clazz.getSuperclass(), self.type_solver), type_parameters));
		}
		return Optional::of(ReferenceTypeImpl::new(ReflectionClassDeclaration::new(&self.clazz.getSuperclass(), self.type_solver)));
	}

	pub fn get_interfaces(&self) -> java::util::List {
		let interfaces: List = ArrayList::new();
		for super_interface in self.clazz.getGenericInterfaces() {
			if java::lang::instance_of::<ParameterizedType>(super_interface) {
				let parameterized_type: ParameterizedType = super_interface as ParameterizedType;
				let type_parameters: List = Arrays::stream(&parameterized_type.getActualTypeArguments()).map(|t| ReflectionFactory::type_usage_for(t, self.type_solver)?).collect(&Collectors::toList());
				interfaces.add(ReferenceTypeImpl::new(ReflectionInterfaceDeclaration::new((super_interface as ParameterizedType).getRawType() as Class, self.type_solver), type_parameters));
			} else {
				interfaces.add(ReferenceTypeImpl::new(ReflectionInterfaceDeclaration::new(super_interface as Class, self.type_solver)));
			}
		}
		return interfaces;
	}

	pub fn get_ancestors(&self) -> java::util::List {
		let ancestors: List = LinkedList::new();
		if (self.type_declaration.is_class() || self.type_declaration.is_record()) && !java::lang::class_of::<Object>().getCanonicalName().equals(&self.clazz.getCanonicalName()) {
			if self.get_super_class()?.isPresent() {
				let super_class: ReferenceTypeImpl = self.get_super_class()?.get();
				ancestors.add(super_class);
			} else {
				// Inject the implicitly added extends java.lang.Object
				let object: ReferenceTypeImpl = ReferenceTypeImpl::new(ReflectionClassDeclaration::new(java::lang::class_of::<Object>(), self.type_solver));
				ancestors.add(object);
			}
		}
		ancestors.addAll(&self.get_interfaces()?);
		return ancestors;
	}

	pub fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		for field in self.clazz.getDeclaredFields() {
			if field.getName().equals(name) {
				return ReflectionFieldDeclaration::new(field, self.type_solver);
			}
		}
		for ancestor in self.type_declaration.get_all_ancestors() {
			if ancestor.get_type_declaration().isPresent() {
				let type_declaration: ResolvedReferenceTypeDeclaration = ancestor.get_type_declaration().get();
				if type_declaration.has_field(name) {
					let reflection_field_declaration: ReflectionFieldDeclaration = type_declaration.get_field(name)? as ReflectionFieldDeclaration;
					return reflection_field_declaration.replace_type(&ancestor.get_field_type(name)?.get());
				}
			}
		}
		return Err(UnsolvedSymbolException::new(name, "Field in " + self));
	}

	pub fn has_field(&self, name: &java::lang::String) -> bool {
		// First consider fields declared on this class
		for field in self.clazz.getDeclaredFields() {
			if field.getName().equals(name) {
				return true;
			}
		}
		// Then consider fields inherited from ancestors
		for ancestor in self.type_declaration.get_all_ancestors() {
			if ancestor.get_type_declaration().isPresent() && ancestor.get_type_declaration().get().has_field(name) {
				return true;
			}
		}
		return false;
	}

	pub fn get_all_fields(&self) -> java::util::List {
		let fields: ArrayList = ArrayList::new();
		// First consider fields declared on this class
		for field in self.clazz.getDeclaredFields() {
			fields.add(ReflectionFieldDeclaration::new(field, self.type_solver));
		}
		// Then consider fields inherited from ancestors
		for ancestor in self.type_declaration.get_all_ancestors() {
			ancestor.get_type_declaration().ifPresent(|ancestor_type_declaration| {
				fields.addAll(&ancestor_type_declaration.get_all_fields());
			});
		}
		return fields;
	}

	pub fn get_declared_methods(&self) -> java::util::Set {
		return Arrays::stream(&self.clazz.getDeclaredMethods()).filter(|m| !m.isSynthetic() && !m.isBridge()).map(|m| ReflectionMethodDeclaration::new(m, self.type_solver)).collect(&Collectors::toSet());
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		let params: List = ArrayList::new();
		for tv in self.clazz.getTypeParameters() {
			params.add(ReflectionTypeParameter::new(tv, true, self.type_solver));
		}
		return params;
	}

	pub fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if java::lang::instance_of::<NullType>(r#type) {
			return true;
		}
		if java::lang::instance_of::<LambdaArgumentTypePlaceholder>(r#type) {
			return self.is_functional_interface();
		}
		if r#type.is_array() {
			return false;
		}
		if r#type.is_primitive() {
			return false;
		}
		if r#type.describe().equals(&self.type_declaration.get_qualified_name()) {
			return true;
		}
		if java::lang::instance_of::<ReferenceTypeImpl>(r#type) {
			let other_type_declaration: ReferenceTypeImpl = r#type as ReferenceTypeImpl;
			if other_type_declaration.get_type_declaration().isPresent() {
				return other_type_declaration.get_type_declaration().get().can_be_assigned_to(self.type_declaration);
			}
		}
		return false;
	}

	pub fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool {
		for a in self.clazz.getDeclaredAnnotations() {
			if a.annotationType().getCanonicalName().equals(canonical_name) {
				return true;
			}
		}
		return false;
	}

	fn is_functional_interface(&self) -> bool {
		return FunctionalInterfaceLogic::get_functional_method(self.type_declaration).isPresent();
	}

	pub fn get_constructors(&self) -> java::util::List {
		return Arrays::stream(&self.clazz.getDeclaredConstructors()).filter(|m| !m.isSynthetic()).map(|m| ReflectionConstructorDeclaration::new(m, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn container_type(&self) -> java::util::Optional {
		let declaring_class: Class = self.clazz.getDeclaringClass();
		return if declaring_class == null { Optional::empty() } else { Optional::of(&ReflectionFactory::type_declaration_for(declaring_class, self.type_solver)?) };
	}
}