use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast::AllFieldsConstructor;
use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::Modifier;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::ast::expr::AnnotationExpr;
use crate::com::github::javaparser::ast::expr::SimpleName;
use crate::com::github::javaparser::ast::nodeTypes::modifiers::NodeWithAbstractModifier;
use crate::com::github::javaparser::ast::type::Type;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::AnnotationDeclarationMetaModel;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;
use crate::com::github::javaparser::resolution::Resolvable;
use crate::com::github::javaparser::resolution::declarations::ResolvedAnnotationDeclaration;
use java::util::Optional;
use java::util::function::Consumer;

/// An annotation type declaration.<br>{@code @interface X { ... }}
/// @author Julio Vilmar Gesser
pub trait AnnotationDeclaration: crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn add_field(&self, r#type: &crate::com::github::javaparser::ast::type::type::Type, name: &java::lang::String, modifiers: &[Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
}

pub struct AnnotationDeclaration;

impl crate::com::github::javaparser::ast::node::Node for AnnotationDeclaration {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self)nullnull
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self)nullnull
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self)nullnull
	fn create_default_printer(&self)nullnull
	fn create_default_printer(&self)nullnull
	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self)nullnull
	/// This is a comment associated with this node.
	/// @return comment property
	fn get_comment(&self)nullnull
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self)nullnull
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self)nullnull
	fn set_token_range(&mut self, token_range: null)nullnull
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&mut self, comment: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&mut self, comment: null)nullnull
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self)nullnull
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self)nullnull
	fn hash_code(&self)nullnull
	fn equals(&self, obj: null)nullnull
	fn get_parent_node(&self)nullnull
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self)nullnull
	fn add_orphan_comment(&self, comment: null)nullnull
	fn remove_orphan_comment(&self, comment: null)nullnull
	/// This is a list of Comment which are inside the node and are not associated
	/// with any meaningful AST Node.
	/// <p>
	/// For example, comments at the end of methods (immediately before the parenthesis)
	/// or at the end of CompilationUnit are orphan comments.
	/// <p>
	/// When more than one comment preceeds a statement, the one immediately preceding it
	/// it is associated with the statements, while the others are orphans.
	/// <p>
	/// Changes to this list are not persisted.
	/// @return all comments that cannot be attributed to a concept
	fn get_orphan_comments(&self)nullnull
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self)nullnull
	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	fn set_parent_node(&mut self, new_parent_node: null)nullnull
	fn set_as_parent_node_of(&self, child_node: null)nullnull
	fn try_add_import_to_parent_compilation_unit(&self, clazz: null)nullnull
	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_child_nodes_by_type(&self, clazz: null)nullnull
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_nodes_by_type(&self, clazz: null)nullnull
	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	fn get_data(&self, key: null)nullnull
	/// Gets data for this node using the given key or returns an {@code Optional.empty()}.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @see DataKey
	fn find_data(&self, key: null)nullnull
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self)nullnull
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data(&mut self, key: null, object: null)nullnull
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: null)nullnull
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: null)nullnull
	fn remove(&self, node: null)nullnull
	fn replace(&mut self, node: null, replacement_node: null)nullnull
	/// Forcibly removes this node from the AST.
	/// If it cannot be removed from the parent with remove(),
	/// it will try to remove its parent instead,
	/// until it finds a node that can be removed,
	/// or no parent can be found.
	/// <p>
	/// Since everything at CompilationUnit level is removable,
	/// this method will only (silently) fail when the node is in a detached AST fragment.
	fn remove_forced(&mut self)nullnull
	fn get_parent_node_for_children(&self)nullnull
	fn set_as_parent_node_of(&self, child_node: null)nullnull
	fn notify_property_change(&self, property: null, old_value: null, new_value: null)nullnull
	fn unregister(&self, observer: null)nullnull
	fn register(&self, observer: null)nullnull
	fn register(&self, observer: null)nullnull
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: null)nullnull
	fn is_registered(&self, observer: null)nullnull
	fn remove(&self, node: null)nullnull
	fn remove_comment(&mut self)nullnull
	fn clone(&self) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration { self.accept(CloneVisitor::new(), null) as AnnotationDeclaration }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::annotation_declaration_meta_model::AnnotationDeclarationMetaModel { JavaParserMetaModel::annotationDeclarationMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self)nullnull
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: null)nullnull
	fn replace(&mut self, node: null, replacement_node: null)nullnull
	/// Finds the root node of this AST by finding the topmost parent.
	fn find_root_node(&self)nullnull
	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	fn find_compilation_unit(&self)nullnull
	fn get_line_ending_style_or_default(&self, default_line_separator: null)nullnull
	fn get_line_ending_style(&self)nullnull
	fn get_symbol_resolver(&self)nullnull
	fn tree_iterator(&self, traversal: null)nullnull
	fn tree_iterable(&self, traversal: null)nullnull
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: null)nullnull
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: null)nullnull
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all(&self, node_type: null)nullnull
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all(&self, node_type: null)nullnull
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all(&self, node_type: null)nullnull
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first(&self, traversal: null, consumer: null)nullnull
	/*
	     * Find a node by a range. The search is performed on the current node and its children.
	     */
	fn find_by_range(&self, range: null)nullnull
	/// Determines whether this node is an ancestor of the given node. A node is <i>not</i> an ancestor of itself.
	/// @param descendant the node for which to determine whether it has this node as an ancestor.
	/// @return {@code true} if this node is an ancestor of the given node, and {@code false} otherwise.
	/// @see HasParentNode#isDescendantOf(Node)
	fn is_ancestor_of(&self, descendant: null)nullnull
	/*
	     * Returns true if the node has an (optional) scope expression eg. method calls (object.method())
	     */
	fn has_scope(&self)nullnull
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self)nullnull
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self)nullnull
	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(&self, node: null, levels: null)nullnull
}

impl crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration for AnnotationDeclaration {
	fn get_annotations(&self)nullnull
	fn set_annotations(&mut self, annotations: null)nullnull
	fn is_annotation_declaration(&self) -> bool { true }
	fn as_annotation_declaration(&self) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration { self }
	fn is_annotation_member_declaration(&self)nullnull
	fn as_annotation_member_declaration(&self)nullnull
	fn is_callable_declaration(&self)nullnull
	fn as_callable_declaration(&self)nullnull
	fn is_class_or_interface_declaration(&self)nullnull
	fn as_class_or_interface_declaration(&self)nullnull
	fn is_constructor_declaration(&self)nullnull
	fn as_constructor_declaration(&self)nullnull
	fn is_compact_constructor_declaration(&self)nullnull
	fn as_compact_constructor_declaration(&self)nullnull
	fn is_enum_constant_declaration(&self)nullnull
	fn as_enum_constant_declaration(&self)nullnull
	fn is_enum_declaration(&self)nullnull
	fn as_enum_declaration(&self)nullnull
	fn is_field_declaration(&self)nullnull
	fn as_field_declaration(&self)nullnull
	fn is_initializer_declaration(&self)nullnull
	fn as_initializer_declaration(&self)nullnull
	fn is_method_declaration(&self)nullnull
	fn as_method_declaration(&self)nullnull
	fn is_type_declaration(&self)nullnull
	fn as_type_declaration(&self)nullnull
	fn if_annotation_declaration(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_annotation_member_declaration(&self, action: null)nullnull
	fn if_callable_declaration(&self, action: null)nullnull
	fn if_class_or_interface_declaration(&self, action: null)nullnull
	fn if_constructor_declaration(&self, action: null)nullnull
	fn if_enum_constant_declaration(&self, action: null)nullnull
	fn if_enum_declaration(&self, action: null)nullnull
	fn if_field_declaration(&self, action: null)nullnull
	fn if_initializer_declaration(&self, action: null)nullnull
	fn if_method_declaration(&self, action: null)nullnull
	fn if_type_declaration(&self, action: null)nullnull
	fn if_record_declaration(&self, action: null)nullnull
	fn if_compact_constructor_declaration(&self, action: null)nullnull
	fn to_annotation_declaration(&self) -> java::util::Optional { Optional::of(self) }
	fn to_annotation_member_declaration(&self)nullnull
	fn to_callable_declaration(&self)nullnull
	fn to_class_or_interface_declaration(&self)nullnull
	fn to_constructor_declaration(&self)nullnull
	fn to_enum_constant_declaration(&self)nullnull
	fn to_enum_declaration(&self)nullnull
	fn to_field_declaration(&self)nullnull
	fn to_initializer_declaration(&self)nullnull
	fn to_method_declaration(&self)nullnull
	fn to_type_declaration(&self)nullnull
	fn is_record_declaration(&self)nullnull
	fn as_record_declaration(&self)nullnull
	fn to_record_declaration(&self)nullnull
	fn to_compact_constructor_declaration(&self)nullnull
}

impl crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration for AnnotationDeclaration {
	/// Adds the given declaration to the specified type.
	/// @param decl member declaration
	fn add_member(&self, decl: null)nullnull
	fn get_members(&self)nullnull
	/// Return the modifiers of this type declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self)nullnull
	fn set_members(&mut self, members: null)nullnull
	fn set_modifiers(&mut self, modifiers: null)nullnull
	fn set_name(&mut self, name: null)nullnull
	fn get_name(&self)nullnull
	/// @return is this type's parent a CompilationUnit?
	fn is_top_level_type(&self)nullnull
	/// @return methods or constructors whose signatures match the passed signature.
	fn get_callables_with_signature(&self, signature: null)nullnull
	/// Returns the fully qualified name of this type, derived only from information available in this compilation unit. (So no symbol solving happens.)
	/// If the declared type is a local class declaration, it will return Optional.empty().
	/// If the declared type is a local record declaration, it will return Optional.empty().
	/// If the declared type is not contained in a compilation unit, it will return Optional.empty().
	/// @see com.github.javaparser.ast.stmt.LocalClassDeclarationStmt
	/// @see com.github.javaparser.ast.stmt.LocalRecordDeclarationStmt
	fn get_fully_qualified_name(&self)nullnull
	/// @return is this type's parent a TypeDeclaration?
	/// NOTE: many people are confused over terminology. Refer to https://docs.oracle.com/javase/tutorial/java/javaOO/nested.html .
	fn is_nested_type(&self)nullnull
	fn resolve(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration { self.get_symbol_resolver().resolve_declaration(self, ResolvedAnnotationDeclaration.class) }
}

impl crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration for AnnotationDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn add_field(&self, r#type: &crate::com::github::javaparser::ast::type::type::Type, name: &java::lang::String, modifiers: &[Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return Err(IllegalStateException::new("Cannot add a field to an annotation declaration."));
	}
}

impl AnnotationDeclaration {
	pub fn new() -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		this(null, NodeList::new(), NodeList::new(), SimpleName::new(), NodeList::new());
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		this(null, modifiers, NodeList::new(), SimpleName::new(name), NodeList::new());
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, members: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		this(null, modifiers, annotations, name, members);
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, members: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		super(token_range, modifiers, annotations, name, members);
		self.custom_initialization();
	}
}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_abstract_modifier::NodeWithAbstractModifier for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for AnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::resolvable::Resolvable for AnnotationDeclaration {}

impl java::lang::Cloneable for AnnotationDeclaration {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_javadoc::NodeWithJavadoc for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_access_modifiers::NodeWithAccessModifiers for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_public_modifier::NodeWithPublicModifier for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_private_modifier::NodeWithPrivateModifier for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_protected_modifier::NodeWithProtectedModifier for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_static_modifier::NodeWithStaticModifier for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_strictfp_modifier::NodeWithStrictfpModifier for AnnotationDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for AnnotationDeclaration {}