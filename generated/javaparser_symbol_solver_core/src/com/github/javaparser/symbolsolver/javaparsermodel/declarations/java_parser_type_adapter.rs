use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters;
use javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct JavaParserTypeAdapter<T: javaparser_core::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName+javaparser_core::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers+javaparser_core::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations> {
	wrapped_node: T,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl<T: javaparser_core::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName+javaparser_core::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers+javaparser_core::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations> JavaParserTypeAdapter {
	pub fn new(wrapped_node: T, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_adapter::JavaParserTypeAdapter {
		let mut self_ = JavaParserTypeAdapter {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_package_name(&self) -> java::lang::String {
		return AstResolutionUtils::get_package_name(self.wrapped_node);
	}

	pub fn get_class_name(&self) -> java::lang::String {
		return AstResolutionUtils::get_class_name("", self.wrapped_node);
	}

	pub fn get_qualified_name(&self) -> java::lang::String {
		let container_name: String = AstResolutionUtils::container_name(&self.wrapped_node.get_parent_node().orElse(null));
		if container_name.isEmpty() {
			return self.wrapped_node.get_name().get_id();
		}
		return container_name + "." + self.wrapped_node.get_name().get_id();
	}

	pub fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		let ancestors_of_other: List = other.get_all_ancestors();
		ancestors_of_other.add(ReferenceTypeImpl::new(other));
		for ancestor_of_other in ancestors_of_other {
			if ancestor_of_other.get_qualified_name().equals(&self.get_qualified_name()) {
				return true;
			}
		}
		return false;
	}

	pub fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if r#type.is_null() {
			return true;
		}
		if r#type.is_reference_type() {
			let other: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(&r#type.describe())?;
			return self.is_assignable_by(other);
		}
		return Err(UnsupportedOperationException::new());
	}

	/// Resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	pub fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if java::lang::instance_of::<NodeWithTypeParameters<?>>(self.wrapped_node) {
			let type_parameters: NodeList<TypeParameter> = (self.wrapped_node as NodeWithTypeParameters<?>).get_type_parameters();
			for type_parameter in type_parameters {
				if type_parameter.get_name().get_id().equals(name) {
					return SymbolReference::solved(JavaParserTypeVariableDeclaration::new(type_parameter, self.type_solver));
				}
			}
		}
		// Member classes & interfaces
		for member in self.wrappedNode.get_members() {
			if java::lang::instance_of::<TypeDeclaration>(member) {
				let internal_type: TypeDeclaration<?> = member as TypeDeclaration<?>;
				let prefix: String = internal_type.get_name().as_string() + ".";
				if internal_type.get_name().get_id().equals(name) {
					if java::lang::instance_of::<ClassOrInterfaceDeclaration>(internal_type) {
						if (internal_type as ClassOrInterfaceDeclaration).is_interface() {
							return SymbolReference::solved(JavaParserInterfaceDeclaration::new(internal_type as ClassOrInterfaceDeclaration, self.type_solver));
						}
						return SymbolReference::solved(JavaParserClassDeclaration::new(internal_type as ClassOrInterfaceDeclaration, self.type_solver));
					}
					if java::lang::instance_of::<EnumDeclaration>(internal_type) {
						return SymbolReference::solved(JavaParserEnumDeclaration::new(internal_type as EnumDeclaration, self.type_solver));
					}
					if java::lang::instance_of::<AnnotationDeclaration>(internal_type) {
						return SymbolReference::solved(JavaParserAnnotationDeclaration::new(internal_type as AnnotationDeclaration, self.type_solver));
					}
					if java::lang::instance_of::<RecordDeclaration>(internal_type) {
						return SymbolReference::solved(JavaParserRecordDeclaration::new(internal_type as RecordDeclaration, self.type_solver));
					}
					return Err(UnsupportedOperationException::new());
				}
				if name.startsWith(prefix) && name.length() > prefix.length() {
					if java::lang::instance_of::<ClassOrInterfaceDeclaration>(internal_type) {
						if (internal_type as ClassOrInterfaceDeclaration).is_interface() {
							return JavaParserInterfaceDeclaration::new(internal_type as ClassOrInterfaceDeclaration, self.type_solver).solve_type(&name.substring(&prefix.length()))?;
						}
						return JavaParserClassDeclaration::new(internal_type as ClassOrInterfaceDeclaration, self.type_solver).solve_type(&name.substring(&prefix.length()))?;
					}
					if java::lang::instance_of::<EnumDeclaration>(internal_type) {
						return SymbolSolver::new(self.type_solver).solve_type_in_type(JavaParserEnumDeclaration::new(internal_type as EnumDeclaration, self.type_solver), &name.substring(&prefix.length()));
					}
					if java::lang::instance_of::<AnnotationDeclaration>(internal_type) {
						return SymbolReference::solved(JavaParserAnnotationDeclaration::new(internal_type as AnnotationDeclaration, self.type_solver));
					}
					return Err(UnsupportedOperationException::new());
				}
			}
		}
		return SymbolReference::unsolved();
	}

	pub fn container_type(&self) -> java::util::Optional {
		return self.wrapped_node.get_parent_node().filter(|parent_node| !(java::lang::instance_of::<CompilationUnit>(parent_node))).map(|node| node.get_symbol_resolver()?.to_type_declaration(node));
	}

	pub fn get_fields_for_declared_variables(&self) -> java::util::List {
		let fields: List = ArrayList::new();
		if self.wrapped_node.get_members() != null {
			for member in self.wrappedNode.get_members() {
				if member.is_field_declaration() {
					let field: FieldDeclaration = member.as_field_declaration()?;
					for vd in field.get_variables() {
						fields.add(JavaParserFieldDeclaration::new(vd, self.type_solver));
					}
				}
			}
		}
		return fields;
	}

	/*
	     * Returns a set of the declared annotation on this type
	     */
	pub fn get_declared_annotations(&self) -> java::util::Set {
		return self.wrapped_node.get_annotations().stream().map(|annotation| annotation.resolve()).collect(&Collectors::toSet());
	}

	/*
	     * Returns a set of the declared methods on this type
	     */
	pub fn get_declared_methods(&self) -> java::util::Set {
		let methods: Set = HashSet::new();
		for member in self.wrapped_node.get_members() {
			if java::lang::instance_of::<MethodDeclaration>(member) {
				methods.add(JavaParserMethodDeclaration::new(member as MethodDeclaration, self.type_solver));
			}
		}
		return methods;
	}

	pub fn internal_types(&self) -> java::util::Set {
		// Use a special Set implementation that avoids calculating the hashCode of the node,
		// since this can be very time-consuming for big node trees, and we are sure there are
		// no duplicates in the members list.
		let res: Set = Collections::newSetFromMap(IdentityHashMap::new());
		for member in self.wrappedNode.get_members() {
			if java::lang::instance_of::<TypeDeclaration>(member) {
				res.add(&JavaParserFacade::get(self.type_solver).get_type_declaration(member as TypeDeclaration));
			}
		}
		return res;
	}
}