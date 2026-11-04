use javaparser_core::com::github::javaparser::resolution::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::Node;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt::CatchClause;
use javaparser_core::com::github::javaparser::ast::stmt::ExplicitConstructorInvocationStmt;
use javaparser_core::com::github::javaparser::ast::r#type::Type;
use javaparser_core::com::github::javaparser::ast::r#type::TypeParameter;
use javaparser_core::com::github::javaparser::quality::NotNull;
use javaparser_core::com::github::javaparser::resolution::SymbolResolver;
use javaparser_core::com::github::javaparser::resolution::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::Value;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations;
use java::util::Optional;

/// This implementation of the SymbolResolver wraps the functionality of the library to make them easily usable
/// from JavaParser nodes.
/// <p>
/// An instance of this class should be created once and then injected in all the CompilationUnit for which we
/// want to enable symbol resolution. To do so the method inject can be used, or you can use
/// {@link com.github.javaparser.ParserConfiguration#setSymbolResolver(SymbolResolver)} and the parser will do the
/// injection for you.
/// @author Federico Tomassetti
pub struct JavaSymbolSolver {
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavaSymbolSolver {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::java_symbol_solver::JavaSymbolSolver {
		self.typeSolver = type_solver;
	}

	/// Register this SymbolResolver into a CompilationUnit, so that symbol resolution becomes available to
	/// all nodes part of the CompilationUnit.
	pub fn inject(&self, destination: &javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit) {
		destination.set_data(Node::SYMBOL_RESOLVER_KEY, self);
	}

	pub fn resolve_declaration<T>(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, result_class: &java::lang::Class) -> T {
		if node instanceof MethodDeclaration {
			return result_class.cast(JavaParserMethodDeclaration::new(node as MethodDeclaration, self.type_solver));
		}
		if node instanceof ClassOrInterfaceDeclaration {
			let resolved: ResolvedReferenceTypeDeclaration = self.to_type_declaration(node)?;
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof EnumDeclaration {
			let resolved: ResolvedReferenceTypeDeclaration = self.to_type_declaration(node)?;
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof RecordDeclaration {
			let resolved: ResolvedReferenceTypeDeclaration = self.to_type_declaration(node)?;
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof EnumConstantDeclaration {
			let enum_declaration: ResolvedEnumDeclaration = node.find_ancestor(EnumDeclaration.class).get().resolve().as_enum();
			let resolved: ResolvedEnumConstantDeclaration = enum_declaration.get_enum_constants().stream().filter(|c| (c as JavaParserEnumConstantDeclaration).get_wrapped_node() == node).findFirst().get();
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof ConstructorDeclaration {
			let constructor_declaration: ConstructorDeclaration = node as ConstructorDeclaration;
			let type_declaration: TypeDeclaration<?> = node.get_parent_node().get() as TypeDeclaration<?>;
			let resolved_type_declaration: ResolvedReferenceTypeDeclaration = self.resolve_declaration(type_declaration, ResolvedReferenceTypeDeclaration.class)?;
			let resolved: ResolvedConstructorDeclaration = resolved_type_declaration.get_constructors().stream().filter(|c| c instanceof JavaParserConstructorDeclaration).filter(|c| (c as JavaParserConstructorDeclaration<?>).get_wrapped_node() == constructor_declaration).findFirst().orElseThrow(|| RuntimeException::new("This constructor cannot be found in its parent. This seems wrong"));
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof AnnotationDeclaration {
			let resolved: ResolvedReferenceTypeDeclaration = self.to_type_declaration(node)?;
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof AnnotationMemberDeclaration {
			let annotation_declaration: ResolvedAnnotationDeclaration = node.find_ancestor(AnnotationDeclaration.class).get().resolve();
			let resolved: ResolvedAnnotationMemberDeclaration = annotation_declaration.get_annotation_members().stream().filter(|c| (c as JavaParserAnnotationMemberDeclaration).get_wrapped_node() == node).findFirst().get();
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof FieldDeclaration {
			let field_declaration: FieldDeclaration = node as FieldDeclaration;
			if field_declaration.get_variables().size() != 1 {
				return Err(RuntimeException::new("Cannot resolve a Field Declaration including multiple variable declarators. Resolve the single variable declarators"));
			}
			let resolved: ResolvedFieldDeclaration = JavaParserFieldDeclaration::new(&field_declaration.get_variable(0), self.type_solver);
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof VariableDeclarator {
			let mut resolved: ResolvedValueDeclaration;
			if node.get_parent_node().isPresent() && node.get_parent_node().get() instanceof FieldDeclaration {
				resolved = JavaParserFieldDeclaration::new(node as VariableDeclarator, self.type_solver);
			} else if node.get_parent_node().isPresent() && node.get_parent_node().get() instanceof VariableDeclarationExpr {
				resolved = JavaParserVariableDeclaration::new(node as VariableDeclarator, self.type_solver);
			} else {
				return Err(UnsupportedOperationException::new("Parent of VariableDeclarator is: " + node.get_parent_node()));
			}
			if result_class.isInstance(resolved) {
				return result_class.cast(resolved);
			}
		}
		if node instanceof MethodCallExpr {
			let result: SymbolReference<ResolvedMethodDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as MethodCallExpr);
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the method declaration corresponding to " + node));
			}
		}
		if node instanceof ObjectCreationExpr {
			let result: SymbolReference<ResolvedConstructorDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as ObjectCreationExpr);
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the constructor declaration corresponding to " + node));
			}
		}
		if node instanceof NameExpr {
			let result: SymbolReference<? extends ResolvedValueDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as NameExpr);
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the value declaration corresponding to " + node));
			}
		}
		if node instanceof MethodReferenceExpr {
			let result: SymbolReference<ResolvedMethodDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as MethodReferenceExpr);
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the method declaration corresponding to " + node));
			}
		}
		if node instanceof FieldAccessExpr {
			let result: SymbolReference<? extends ResolvedValueDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as FieldAccessExpr)?;
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				if "length".equals(&(node as FieldAccessExpr).get_name().get_id()) {
					let scope_type: ResolvedType = (node as FieldAccessExpr).get_scope().calculate_resolved_type();
					if scope_type.is_array() {
						if result_class.isInstance(ArrayLengthValueDeclaration::crate::com::github::javaparser::symbolsolver::java_symbol_solver::ArrayLengthValueDeclaration::INSTANCE) {
							return result_class.cast(ArrayLengthValueDeclaration::crate::com::github::javaparser::symbolsolver::java_symbol_solver::ArrayLengthValueDeclaration::INSTANCE);
						}
					}
				}
				return Err(UnsolvedSymbolException::new("We are unable to find the value declaration corresponding to " + node));
			}
		}
		if node instanceof ThisExpr {
			let result: SymbolReference<ResolvedTypeDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as ThisExpr)?;
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the type declaration corresponding to " + node));
			}
		}
		if node instanceof ExplicitConstructorInvocationStmt {
			let result: SymbolReference<ResolvedConstructorDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as ExplicitConstructorInvocationStmt)?;
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the constructor declaration corresponding to " + node));
			}
		}
		if node instanceof Parameter {
			if ResolvedParameterDeclaration.class.equals(result_class) {
				let parameter: Parameter = node as Parameter;
				let parent_node: Optional<Node> = node.get_parent_node();
				if !parent_node.isPresent() {
					return Err(UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				}
				let parent: Node = parent_node.get() as Node;
				if parent instanceof ConstructorDeclaration {
					let resolved_parameter_declaration: Optional<ResolvedParameterDeclaration> = self.resolve_parameter_declaration(&(parent as ConstructorDeclaration).resolve(), parameter);
					return resolved_parameter_declaration.map(|rpd| result_class.cast(rpd)).orElseThrow(|| UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				} else if parent instanceof MethodDeclaration {
					let resolved_parameter_declaration: Optional<ResolvedParameterDeclaration> = self.resolve_parameter_declaration(&(parent as MethodDeclaration).resolve(), parameter);
					return resolved_parameter_declaration.map(|rpd| result_class.cast(rpd)).orElseThrow(|| UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				} else if parent instanceof RecordDeclaration {
					let resolved_parameter_declaration: Optional<ResolvedParameterDeclaration> = self.resolve_parameter_declaration(&(parent as RecordDeclaration).resolve(), parameter);
					return resolved_parameter_declaration.map(|rpd| result_class.cast(rpd)).orElseThrow(|| UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				} else if parent instanceof LambdaExpr {
					let resolved_parameter_declaration: Optional<ResolvedParameterDeclaration> = self.resolve_parameter_declaration(parameter);
					return resolved_parameter_declaration.map(|rpd| result_class.cast(rpd)).orElseThrow(|| UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				} else if parent instanceof CatchClause {
					let resolved_parameter_declaration: Optional<ResolvedParameterDeclaration> = self.resolve_parameter_declaration(parameter);
					return resolved_parameter_declaration.map(|rpd| result_class.cast(rpd)).orElseThrow(|| UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				} else {
					return Err(UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + node));
				}
			}
		}
		if node instanceof AnnotationExpr {
			let result: SymbolReference<ResolvedAnnotationDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as AnnotationExpr)?;
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the annotation declaration corresponding to " + node));
			}
		}
		if node instanceof TypePatternExpr {
			let result: SymbolReference<? extends ResolvedValueDeclaration> = JavaParserFacade::get(self.type_solver).solve(node as TypePatternExpr);
			if result.is_solved() {
				if result_class.isInstance(&result.get_corresponding_declaration()) {
					return result_class.cast(&result.get_corresponding_declaration());
				}
			} else {
				return Err(UnsolvedSymbolException::new("We are unable to find the method declaration corresponding to " + node));
			}
		}
		return Err(UnsupportedOperationException::new("Unable to find the declaration of type " + result_class.getSimpleName() + " from " + node.getClass().getSimpleName()));
	}

	/*
	     * Resolves constructor or method parameter
	     */
	fn resolve_parameter_declaration(&self, resolved_method_like_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration, parameter: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> java::util::Optional {
		for i in 0..resolved_method_like_declaration.get_number_of_params() {
			if resolved_method_like_declaration.get_param(i).get_name().equals(&parameter.get_name_as_string()) {
				return Optional::of(&resolved_method_like_declaration.get_param(i));
			}
		}
		return Optional::empty();
	}

	/*
	     * Resolves record parameter
	     */
	fn resolve_parameter_declaration(&self, resolved_reference_type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, parameter: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> java::util::Optional {
		let rfd: ResolvedFieldDeclaration = resolved_reference_type_declaration.get_field(&parameter.get_name_as_string())?;
		if rfd == null {
			return Optional::empty();
		}
		let resolved_parameter_declaration: ResolvedParameterDeclaration = || {
			return rfd.get_type();
		};
		return Optional::of(resolved_parameter_declaration);
	}

	/*
	     * Resolves lambda expression parameters and catch clause parameters
	     */
	fn resolve_parameter_declaration(&self, parameter: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> java::util::Optional {
		let resolved_parameter_declaration: ResolvedParameterDeclaration = || {
			let parent_node: Node = parameter.get_parent_node().get();
			if parameter.get_type().is_unknown_type() && parent_node instanceof LambdaExpr {
				let value: Optional<Value> = JavaParserFactory::get_context(parent_node, self.type_solver)?.solve_symbol_as_value(&parameter.get_name_as_string());
				return value.map(|v| v.get_type()).orElseThrow(|| UnsolvedSymbolException::new("We are unable to resolve the parameter declaration corresponding to " + parameter));
			}
			return JavaParserFacade::get(self.type_solver).convert_to_usage(&parameter.get_type())?;
		};
		return Optional::of(resolved_parameter_declaration);
	}

	pub fn to_resolved_type<T>(&self, javaparser_type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type, result_class: &java::lang::Class) -> T {
		let resolved_type: ResolvedType = JavaParserFacade::get(self.type_solver).convert_to_usage(javaparser_type)?;
		if result_class.isInstance(resolved_type) {
			return result_class.cast(resolved_type);
		}
		return Err(UnsupportedOperationException::new("Unable to get the resolved type of class " + result_class.getSimpleName() + " from " + javaparser_type));
	}

	pub fn calculate_type(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return JavaParserFacade::get(self.type_solver).get_type(expression)?;
	}

	pub fn to_type_declaration(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		if node instanceof ClassOrInterfaceDeclaration {
			if (node as ClassOrInterfaceDeclaration).is_interface() {
				return JavaParserInterfaceDeclaration::new(node as ClassOrInterfaceDeclaration, self.type_solver);
			}
			return JavaParserClassDeclaration::new(node as ClassOrInterfaceDeclaration, self.type_solver);
		}
		if node instanceof TypeParameter {
			return JavaParserTypeParameter::new(node as TypeParameter, self.type_solver);
		}
		if node instanceof EnumDeclaration {
			return JavaParserEnumDeclaration::new(node as EnumDeclaration, self.type_solver);
		}
		if node instanceof AnnotationDeclaration {
			return JavaParserAnnotationDeclaration::new(node as AnnotationDeclaration, self.type_solver);
		}
		if node instanceof EnumConstantDeclaration {
			return JavaParserEnumDeclaration::new(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node) as EnumDeclaration, self.type_solver);
		}
		if node instanceof RecordDeclaration {
			return JavaParserRecordDeclaration::new(node as RecordDeclaration, self.type_solver);
		}
		return Err(IllegalArgumentException::new("Cannot get a reference type declaration from " + node.getClass().getCanonicalName()));
	}
}

impl crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver for JavaSymbolSolver {}

/*
     * add possibility to resolve array.length #1695
     */
struct ArrayLengthValueDeclaration;

impl ArrayLengthValueDeclaration {
	fn new() -> crate::com::github::javaparser::symbolsolver::java_symbol_solver::ArrayLengthValueDeclaration {}

	pub fn get_name(&self) -> java::lang::String {
		return "length";
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ResolvedPrimitiveType::INT;
	}

	pub fn is_array_length(&self) -> bool {
		return true;
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for ArrayLengthValueDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ArrayLengthValueDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ArrayLengthValueDeclaration {}

static INSTANCE: crate::com::github::javaparser::symbolsolver::java_symbol_solver::ArrayLengthValueDeclaration = ArrayLengthValueDeclaration::new();