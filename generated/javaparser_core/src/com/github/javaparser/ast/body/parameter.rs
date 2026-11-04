use crate::com::github::javaparser::utils::Utils::assertNotNull;
use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::expr::AnnotationExpr;
use crate::com::github::javaparser::ast::expr::SimpleName;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithAnnotations;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithSimpleName;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithType;
use crate::com::github::javaparser::ast::nodeTypes::modifiers::NodeWithFinalModifier;
use crate::com::github::javaparser::ast::observer::ObservableProperty;
use crate::com::github::javaparser::ast::type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::type::Type;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::ParameterMetaModel;
use crate::com::github::javaparser::resolution::Resolvable;
use crate::com::github::javaparser::resolution::declarations::ResolvedParameterDeclaration;

/// The parameters to a method or lambda. Lambda parameters may have inferred types, in that case "type" is UnknownType.
/// <br>Note that <a href="https://en.wikipedia.org/wiki/Parameter_(computer_programming)#Parameters_and_arguments">parameters
/// are different from arguments.</a> <br>"String x" and "float y" are the parameters in {@code int abc(String x, float
/// y) {...}}
/// <br>All annotations preceding the type will be set on this object, not on the type.
/// JavaParser doesn't know if it they are applicable to the parameter or the type.
/// @author Julio Vilmar Gesser
pub trait Parameter: crate::com::github::javaparser::ast::node::Node {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn get_type(&self) -> crate::com::github::javaparser::ast::type::type::Type;
	fn is_var_args(&self) -> bool;
	fn set_type(&mut self, r#type: &crate::com::github::javaparser::ast::type::type::Type) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	fn set_var_args(&mut self, is_var_args: bool) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	/// @return the list returned could be immutable (in that case it will be empty)
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn get_name(&self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
	/// Return the modifiers of this parameter declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// @param annotations a null value is currently treated as an empty list. This behavior could change in the future,
	/// so please avoid passing null
	fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	fn set_name(&mut self, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	fn set_modifiers(&mut self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	fn get_var_args_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn set_var_args_annotations(&mut self, var_args_annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	fn resolve(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
	/// Record components (parameters here) are implicitly final, even without the explicitly-added modifier.
	/// https://openjdk.java.net/jeps/359#Restrictions-on-records
	/// If wanting to find out if the keyword {@code final} has been explicitly added to this parameter,
	/// you should use {@code node.hasModifier(Modifier.Keyword.FINAL)}
	/// @return true if the node parameter is explicitly final (keyword attached) or implicitly final (e.g. parameters to a record)
	fn is_final(&self) -> bool;
}

pub struct Parameter {
	r#type: crate::com::github::javaparser::ast::type::type::Type,
	is_var_args: bool,
	var_args_annotations: crate::com::github::javaparser::ast::node_list::NodeList,
	modifiers: crate::com::github::javaparser::ast::node_list::NodeList,
	annotations: crate::com::github::javaparser::ast::node_list::NodeList,
	name: crate::com::github::javaparser::ast::expr::simple_name::SimpleName,
}

impl crate::com::github::javaparser::ast::node::Node for Parameter {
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
	fn remove(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.annotations.size() {
			if self.annotations.get(i) == node {
				self.annotations.remove(i);
				return true;
			}
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.remove(i);
				return true;
			}
		}
		for i in 0..self.var_args_annotations.size() {
			if self.var_args_annotations.get(i) == node {
				self.var_args_annotations.remove(i);
				return true;
			}
		}
		return super.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.annotations.size() {
			if self.annotations.get(i) == node {
				self.annotations.set(i, replacement_node as AnnotationExpr)?;
				return true;
			}
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.set(i, replacement_node as Modifier)?;
				return true;
			}
		}
		if node == self.name {
			self.set_name(replacement_node as SimpleName)?;
			return true;
		}
		if node == self.r#type {
			self.set_type(replacement_node as Type)?;
			return true;
		}
		for i in 0..self.var_args_annotations.size() {
			if self.var_args_annotations.get(i) == node {
				self.var_args_annotations.set(i, replacement_node as AnnotationExpr)?;
				return true;
			}
		}
		return super.replace(node, replacement_node);
	}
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
	fn remove(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.annotations.size() {
			if self.annotations.get(i) == node {
				self.annotations.remove(i);
				return true;
			}
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.remove(i);
				return true;
			}
		}
		for i in 0..self.var_args_annotations.size() {
			if self.var_args_annotations.get(i) == node {
				self.var_args_annotations.remove(i);
				return true;
			}
		}
		return super.remove(node);
	}
	fn remove_comment(&mut self)nullnull
	fn clone(&self) -> crate::com::github::javaparser::ast::body::parameter::Parameter { self.accept(CloneVisitor::new(), null) as Parameter }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::parameter_meta_model::ParameterMetaModel { JavaParserMetaModel::parameterMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self)nullnull
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: null)nullnull
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.annotations.size() {
			if self.annotations.get(i) == node {
				self.annotations.set(i, replacement_node as AnnotationExpr)?;
				return true;
			}
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.set(i, replacement_node as Modifier)?;
				return true;
			}
		}
		if node == self.name {
			self.set_name(replacement_node as SimpleName)?;
			return true;
		}
		if node == self.r#type {
			self.set_type(replacement_node as Type)?;
			return true;
		}
		for i in 0..self.var_args_annotations.size() {
			if self.var_args_annotations.get(i) == node {
				self.var_args_annotations.set(i, replacement_node as AnnotationExpr)?;
				return true;
			}
		}
		return super.replace(node, replacement_node);
	}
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

impl crate::com::github::javaparser::ast::body::parameter::Parameter for Parameter {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_type(&self) -> crate::com::github::javaparser::ast::type::type::Type { self.r#type }
	fn is_var_args(&self) -> bool { self.is_var_args }
	fn set_type(&mut self, r#type: &crate::com::github::javaparser::ast::type::type::Type) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(r#type)?;
		if r#type == self.type {
			return self;
		}
		self.notify_property_change(ObservableProperty::TYPE, self.type, r#type);
		if self.type != null {
			self.type.set_parent_node(null);
		}
		self.type = r#type;
		self.set_as_parent_node_of(r#type);
		return self;
	}
	fn set_var_args(&mut self, is_var_args: bool) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		if is_var_args == self.isVarArgs {
			return self;
		}
		self.notify_property_change(ObservableProperty::VAR_ARGS, self.isVarArgs, is_var_args);
		self.isVarArgs = is_var_args;
		return self;
	}
	/// @return the list returned could be immutable (in that case it will be empty)
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.annotations }
	fn get_name(&self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName { self.name }
	/// Return the modifiers of this parameter declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.modifiers }
	/// @param annotations a null value is currently treated as an empty list. This behavior could change in the future,
	/// so please avoid passing null
	fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(annotations)?;
		if annotations == self.annotations {
			return self;
		}
		self.notify_property_change(ObservableProperty::ANNOTATIONS, self.annotations, annotations);
		if self.annotations != null {
			self.annotations.set_parent_node(null);
		}
		self.annotations = annotations;
		self.set_as_parent_node_of(annotations);
		return self;
	}
	fn set_name(&mut self, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(name)?;
		if name == self.name {
			return self;
		}
		self.notify_property_change(ObservableProperty::NAME, self.name, name);
		if self.name != null {
			self.name.set_parent_node(null);
		}
		self.name = name;
		self.set_as_parent_node_of(name);
		return self;
	}
	fn set_modifiers(&mut self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(modifiers)?;
		if modifiers == self.modifiers {
			return self;
		}
		self.notify_property_change(ObservableProperty::MODIFIERS, self.modifiers, modifiers);
		if self.modifiers != null {
			self.modifiers.set_parent_node(null);
		}
		self.modifiers = modifiers;
		self.set_as_parent_node_of(modifiers);
		return self;
	}
	fn get_var_args_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.var_args_annotations }
	fn set_var_args_annotations(&mut self, var_args_annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(var_args_annotations)?;
		if var_args_annotations == self.varArgsAnnotations {
			return self;
		}
		self.notify_property_change(ObservableProperty::VAR_ARGS_ANNOTATIONS, self.varArgsAnnotations, var_args_annotations);
		if self.varArgsAnnotations != null {
			self.varArgsAnnotations.set_parent_node(null);
		}
		self.varArgsAnnotations = var_args_annotations;
		self.set_as_parent_node_of(var_args_annotations);
		return self;
	}
	fn resolve(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration { self.get_symbol_resolver().resolve_declaration(self, ResolvedParameterDeclaration.class) }
	/// Record components (parameters here) are implicitly final, even without the explicitly-added modifier.
	/// https://openjdk.java.net/jeps/359#Restrictions-on-records
	/// If wanting to find out if the keyword {@code final} has been explicitly added to this parameter,
	/// you should use {@code node.hasModifier(Modifier.Keyword.FINAL)}
	/// @return true if the node parameter is explicitly final (keyword attached) or implicitly final (e.g. parameters to a record)
	fn is_final(&self) -> bool {
		// RecordDeclaration-specific code
		if self.get_parent_node().isPresent() {
			let parent_node: Node = self.get_parent_node().get();
			if parent_node instanceof RecordDeclaration {
				return true;
			}
		}
		// Otherwise use the default implementation.
		return NodeWithFinalModifier.super.is_final();
	}
}

impl Parameter {
	pub fn new() -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		this(null, NodeList::new(), NodeList::new(), ClassOrInterfaceType::new(), false, NodeList::new(), SimpleName::new());
	}

	pub fn new(r#type: &crate::com::github::javaparser::ast::type::type::Type, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		this(null, NodeList::new(), NodeList::new(), r#type, false, NodeList::new(), name);
	}

	pub fn new(r#type: &crate::com::github::javaparser::ast::type::type::Type, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		this(null, NodeList::new(), NodeList::new(), r#type, false, NodeList::new(), SimpleName::new(name));
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::type::type::Type, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		this(null, modifiers, NodeList::new(), r#type, false, NodeList::new(), name);
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::type::type::Type, is_var_args: bool, var_args_annotations: &crate::com::github::javaparser::ast::node_list::NodeList, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		this(null, modifiers, annotations, r#type, is_var_args, var_args_annotations, name);
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::type::type::Type, is_var_args: bool, var_args_annotations: &crate::com::github::javaparser::ast::node_list::NodeList, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		super(token_range);
		self.set_modifiers(modifiers);
		self.set_annotations(annotations);
		self.set_type(r#type);
		self.set_var_args(is_var_args);
		self.set_var_args_annotations(var_args_annotations);
		self.set_name(name);
		self.custom_initialization();
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_type::NodeWithType for Parameter {}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for Parameter {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for Parameter {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_final_modifier::NodeWithFinalModifier for Parameter {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for Parameter {}

impl crate::com::github::javaparser::resolution::resolvable::Resolvable for Parameter {}

impl java::lang::Cloneable for Parameter {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for Parameter {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for Parameter {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for Parameter {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for Parameter {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for Parameter {}