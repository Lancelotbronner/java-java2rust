use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::ast::r#type::r#type::Type;
use javaparser_core::com::github::javaparser::resolution;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::value::Value;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_class_declaration::JavaParserClassDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_interface_declaration::JavaParserInterfaceDeclaration;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_declaration::ReflectionAnnotationDeclaration;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_class_declaration::ReflectionClassDeclaration;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_enum_declaration::ReflectionEnumDeclaration;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_interface_declaration::ReflectionInterfaceDeclaration;
use java::util::List;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct SymbolSolver {
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl SymbolSolver {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver {
		let mut self_ = SymbolSolver {
			type_solver: null,
		};

		if type_solver == null {
			return Err(IllegalArgumentException::new("Missing Parameter - Cannot initialise a SymbolSolver, without a way to solve types."));
		}
		self_.typeSolver = type_solver;
		self_
	}

	pub fn solve_symbol(&self, name: &java::lang::String, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return context.solve_symbol(name);
	}

	pub fn solve_symbol(&self, name: &java::lang::String, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve_symbol(name, &JavaParserFactory::get_context(node, self.type_solver)?);
	}

	pub fn solve_symbol_as_value(&self, name: &java::lang::String, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> java::util::Optional {
		return context.solve_symbol_as_value(name);
	}

	pub fn solve_symbol_as_value(&self, name: &java::lang::String, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		let context: Context = JavaParserFactory::get_context(node, self.type_solver)?;
		return self.solve_symbol_as_value(name, context);
	}

	pub fn solve_type(&self, name: &java::lang::String, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return context.solve_type(name);
	}

	pub fn solve_type(&self, name: &java::lang::String, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve_type(name, &JavaParserFactory::get_context(node, self.type_solver)?);
	}

	pub fn solve_method(&self, method_name: &java::lang::String, arguments_types: &java::util::List, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let decl: SymbolReference<ResolvedMethodDeclaration> = context.solve_method(method_name, arguments_types, false);
		if !decl.is_solved() {
			return Err(UnsolvedSymbolException::new(&context.toString(), method_name));
		}
		return MethodUsage::new(&decl.get_corresponding_declaration());
	}

	pub fn solve_method(&self, method_name: &java::lang::String, arguments_types: &java::util::List, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return self.solve_method(method_name, arguments_types, &JavaParserFactory::get_context(node, self.type_solver)?)?;
	}

	pub fn solve_type(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		if java::lang::instance_of::<ClassOrInterfaceType>(r#type) {
			// FIXME should call typesolver here!
			let name: String = (r#type as ClassOrInterfaceType).get_name_with_scope();
			let r#ref: SymbolReference<ResolvedTypeDeclaration> = JavaParserFactory::get_context(r#type, self.type_solver)?.solve_type(name);
			if !r#ref.is_solved() {
				return Err(UnsolvedSymbolException::new(&JavaParserFactory::get_context(r#type, self.type_solver)?.toString(), name));
			}
			return r#ref.get_corresponding_declaration();
		}
		return Err(UnsupportedOperationException::new(&r#type.getClass().getCanonicalName()));
	}

	pub fn solve_type_usage(&self, name: &java::lang::String, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let generic_type: Optional = context.solve_generic_type(name);
		if generic_type.isPresent() {
			return generic_type.get();
		}
		let type_declaration: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(name)?;
		return ReferenceTypeImpl::new(type_declaration);
	}

	/// Solve any possible visible symbols including: fields, internal types, type variables, the type itself or its
	/// containers.
	/// <p>
	/// It should contain its own private fields but not inherited private fields.
	pub fn solve_symbol_in_type(&self, type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if java::lang::instance_of::<SymbolResolutionCapability>(type_declaration) {
			return (type_declaration as SymbolResolutionCapability).solve_symbol(name, self.type_solver);
		}
		return SymbolReference::unsolved();
	}

	/// Try to solve a symbol just in the declaration, it does not delegate to the container.
	/// @deprecated Similarly to solveType this should eventually disappear as the symbol resolution logic should be more general
	/// and do not be specific to JavaParser classes like in this case.
	pub fn solve_type_in_type(&self, type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if java::lang::instance_of::<JavaParserClassDeclaration>(type_declaration) {
			return (type_declaration as JavaParserClassDeclaration).solve_type(name)?;
		}
		if java::lang::instance_of::<JavaParserInterfaceDeclaration>(type_declaration) {
			return (type_declaration as JavaParserInterfaceDeclaration).solve_type(name)?;
		}
		return SymbolReference::unsolved();
	}

	/// Convert a {@link Class} into the corresponding {@link ResolvedType}.
	/// @param clazz The class to be converted.
	/// @return The class resolved.
	pub fn class_to_resolved_type(&self, clazz: &java::lang::Class) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if clazz.isPrimitive() {
			return ResolvedPrimitiveType::by_name(&clazz.getName())?;
		}
		let mut declaration: ResolvedReferenceTypeDeclaration;
		if clazz.isAnnotation() {
			declaration = ReflectionAnnotationDeclaration::new(clazz, self.type_solver);
		} else if clazz.isEnum() {
			declaration = ReflectionEnumDeclaration::new(clazz, self.type_solver);
		} else if clazz.isInterface() {
			declaration = ReflectionInterfaceDeclaration::new(clazz, self.type_solver);
		} else {
			declaration = ReflectionClassDeclaration::new(clazz, self.type_solver);
		}
		return ReferenceTypeImpl::new(declaration);
	}
}

impl crate::com::github::javaparser::resolution::solver::Solver for SymbolSolver {}