use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable;
use java::lang::reflect::Method;
use java::lang::reflect::Modifier;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;
use java::util::function::Predicate;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
struct ReflectionMethodResolutionLogic;

impl ReflectionMethodResolutionLogic {
	fn solve_method(name: &java::lang::String, parameter_types: &java::util::List, static_only: bool, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, scope_type: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, clazz: &java::lang::Class) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let methods: List = ArrayList::new();
		let static_only_check: Predicate = |m| !static_only || (static_only && Modifier::isStatic(&m.getModifiers()));
		for method in clazz.getMethods() {
			if method.isBridge() || method.isSynthetic() || !method.getName().equals(name) || !static_only_check.test(method) {
				continue;
			}
			let method_declaration: ResolvedMethodDeclaration = ReflectionMethodDeclaration::new(method, type_solver);
			methods.add(method_declaration);
		}
		for ancestor in scope_type.get_ancestors() {
			ancestor.get_type_declaration().ifPresent(|ancestor_type_declaration| {
				let r#ref: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(ancestor_type_declaration, name, parameter_types, static_only)?;
				if r#ref.is_solved() {
					methods.add(&r#ref.get_corresponding_declaration());
				}
			});
		}
		if scope_type.get_ancestors().isEmpty() {
			let object_class: ReferenceTypeImpl = ReferenceTypeImpl::new(ReflectionClassDeclaration::new(java::lang::class_of::<Object>(), type_solver));
			object_class.get_type_declaration().ifPresent(|object_type_declaration| {
				let r#ref: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(object_type_declaration, name, parameter_types, static_only)?;
				if r#ref.is_solved() {
					methods.add(&r#ref.get_corresponding_declaration());
				}
			});
		}
		return MethodResolutionLogic::find_most_applicable(methods, name, parameter_types, type_solver)?;
	}

	fn solve_method_as_usage(name: &java::lang::String, arguments_types: &mut java::util::List, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &mut java::util::List, scope_type: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, clazz: &java::lang::Class) -> java::util::Optional {
		if type_parameter_values.size() != scope_type.get_type_parameters().size() {
			// if it is zero we are going to ignore them
			if !scope_type.get_type_parameters().isEmpty() {
				// Parameters not specified, so default to Object
				type_parameter_values = ArrayList::new();
				for i in 0..scope_type.get_type_parameters().size() {
					type_parameter_values.add(ReferenceTypeImpl::new(ReflectionClassDeclaration::new(java::lang::class_of::<Object>(), type_solver)));
				}
			}
		}
		let methods: List = ArrayList::new();
		for method in clazz.getMethods() {
			if method.getName().equals(name) && !method.isBridge() && !method.isSynthetic() {
				let method_declaration: ResolvedMethodDeclaration = ReflectionMethodDeclaration::new(method, type_solver);
				let method_usage: MethodUsage = crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_method_resolution_logic::ReflectionMethodResolutionLogic::replace_params(type_parameter_values, scope_type, method_declaration);
				methods.add(method_usage);
			}
		}
		let ancestors: List = scope_type.get_ancestors();
		for ancestor in ancestors {
			if ancestor.get_type_declaration().isPresent() {
				let ancestor_type_declaration: ResolvedReferenceTypeDeclaration = ancestor.get_type_declaration().get();
				let r#ref: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(ancestor_type_declaration, name, arguments_types)?;
				if r#ref.is_solved() {
					let corresponding_declaration: ResolvedMethodDeclaration = r#ref.get_corresponding_declaration();
					let method_usage: MethodUsage = crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_method_resolution_logic::ReflectionMethodResolutionLogic::replace_params(type_parameter_values, ancestor_type_declaration, corresponding_declaration);
					methods.add(method_usage);
				}
			}
		}
		if ancestors.isEmpty() {
			let optional_object_class: Optional = ReferenceTypeImpl::new(ReflectionClassDeclaration::new(java::lang::class_of::<Object>(), type_solver)).get_type_declaration();
			if optional_object_class.isPresent() {
				let r#ref: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(&optional_object_class.get(), name, arguments_types)?;
				if r#ref.is_solved() {
					let usage: MethodUsage = crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_method_resolution_logic::ReflectionMethodResolutionLogic::replace_params(type_parameter_values, &optional_object_class.get(), &r#ref.get_corresponding_declaration());
					methods.add(usage);
				}
			}
		}
		/* final */ let final_type_parameter_values: List = type_parameter_values;
		arguments_types = arguments_types.stream().map(|pt| {
			let mut i: i32 = 0;
			for tp in scope_type.get_type_parameters() {
				pt = pt.replace_type_variables(tp, &final_type_parameter_values.get(i));
				i += 1;
			}
			return pt;
		}).collect(&Collectors::toList());
		return MethodResolutionLogic::find_most_applicable_usage(methods, name, arguments_types, type_solver)?;
	}

	fn replace_params(type_parameter_values: &java::util::List, type_parametrizable: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let mut method_usage: MethodUsage = MethodUsage::new(method_declaration);
		let mut i: i32 = 0;
		// Only replace if we have enough values provided
		if type_parameter_values.size() == type_parametrizable.get_type_parameters().size() {
			for tp in type_parametrizable.get_type_parameters() {
				method_usage = method_usage.replace_type_parameter(tp, &type_parameter_values.get(i))?;
				i += 1;
			}
		}
		for method_type_parameter in method_declaration.get_type_parameters() {
			method_usage = method_usage.replace_type_parameter(method_type_parameter, ResolvedTypeVariable::new(method_type_parameter))?;
		}
		return method_usage;
	}
}