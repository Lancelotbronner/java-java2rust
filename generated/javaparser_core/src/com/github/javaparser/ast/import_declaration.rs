use crate::com::github::javaparser::utils::Utils::assertNotNull;
use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast::expr::Name;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithName;
use crate::com::github::javaparser::ast::observer::ObservableProperty;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::ImportDeclarationMetaModel;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;

/// An import declaration.
/// <br>{@code import com.github.javaparser.JavaParser;}
/// <br>{@code import com.github.javaparser.*;}
/// <br>{@code import com.github.javaparser.JavaParser.*; }
/// <br>{@code import static com.github.javaparser.JavaParser.*;}
/// <br>{@code import static com.github.javaparser.JavaParser.parse;}
/// <p>The name does not include the asterisk or the static keyword.</p>
/// @author Julio Vilmar Gesser
pub trait ImportDeclaration: crate::com::github::javaparser::ast::node::Node {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	/// Retrieves the name of the import (.* is not included.)
	fn get_name(&self) -> crate::com::github::javaparser::ast::expr::name::Name;
	/// Return if the import ends with "*".
	fn is_asterisk(&self) -> bool;
	fn is_module(&self) -> bool;
	fn is_static(&self) -> bool;
	fn set_asterisk(&mut self, is_asterisk: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
	fn set_name(&mut self, name: &crate::com::github::javaparser::ast::expr::name::Name) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
	fn set_static(&mut self, is_static: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
	fn set_module(&mut self, is_module: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
}

pub struct ImportDeclaration {
	name: crate::com::github::javaparser::ast::expr::name::Name,
	is_static: bool,
	is_asterisk: bool,
	is_module: bool,
}

impl crate::com::github::javaparser::ast::node::Node for ImportDeclaration {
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
	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn remove(&mut self)nullnull
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if node == self.name {
			self.set_name(replacement_node as Name)?;
			return true;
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
	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn remove(&mut self)nullnull
	fn remove_comment(&mut self)nullnull
	fn clone(&self) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration { self.accept(CloneVisitor::new(), null) as ImportDeclaration }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::import_declaration_meta_model::ImportDeclarationMetaModel { JavaParserMetaModel::importDeclarationMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self)nullnull
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: null)nullnull
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if node == self.name {
			self.set_name(replacement_node as Name)?;
			return true;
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

impl crate::com::github::javaparser::ast::import_declaration::ImportDeclaration for ImportDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	/// Retrieves the name of the import (.* is not included.)
	fn get_name(&self) -> crate::com::github::javaparser::ast::expr::name::Name { self.name }
	/// Return if the import ends with "*".
	fn is_asterisk(&self) -> bool { self.is_asterisk }
	fn is_module(&self) -> bool { self.is_module }
	fn is_static(&self) -> bool { self.is_static }
	fn set_asterisk(&mut self, is_asterisk: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		if is_asterisk == self.isAsterisk {
			return self;
		}
		self.notify_property_change(ObservableProperty::ASTERISK, self.isAsterisk, is_asterisk);
		self.isAsterisk = is_asterisk;
		return self;
	}
	fn set_name(&mut self, name: &crate::com::github::javaparser::ast::expr::name::Name) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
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
	fn set_static(&mut self, is_static: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		if is_static == self.isStatic {
			return self;
		}
		self.notify_property_change(ObservableProperty::STATIC, self.isStatic, is_static);
		self.isStatic = is_static;
		return self;
	}
	fn set_module(&mut self, is_module: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		if is_module == self.isModule {
			return self;
		}
		self.notify_property_change(ObservableProperty::MODULE, self.isModule, is_module);
		self.isModule = is_module;
		return self;
	}
}

impl ImportDeclaration {
	fn new() -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		this(null, Name::new(), false, false, false);
	}

	pub fn new(name: &java::lang::String, is_static: bool, is_asterisk: bool, is_module: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		// create an import declaration of the form ‘x.*’.
		this(null, &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::get_name_from_string(name), is_static, if is_asterisk { is_asterisk } else { crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::has_asterisk(name) }, is_module);
	}

	pub fn new(name: &java::lang::String, is_static: bool, is_asterisk: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		// create an import declaration of the form ‘x.*’.
		this(null, &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::get_name_from_string(name), is_static, if is_asterisk { is_asterisk } else { crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::has_asterisk(name) });
	}

	pub fn new(name: &crate::com::github::javaparser::ast::expr::name::Name, is_static: bool, is_asterisk: bool, is_module: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		this(null, name, is_static, is_asterisk, is_module);
	}

	pub fn new(name: &crate::com::github::javaparser::ast::expr::name::Name, is_static: bool, is_asterisk: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		this(null, name, is_static, is_asterisk);
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, name: &crate::com::github::javaparser::ast::expr::name::Name, is_static: bool, is_asterisk: bool, is_module: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		super(token_range);
		self.set_name(name);
		self.set_static(is_static);
		self.set_asterisk(is_asterisk);
		self.set_module(is_module);
		self.custom_initialization();
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, name: &crate::com::github::javaparser::ast::expr::name::Name, is_static: bool, is_asterisk: bool) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		super(token_range);
		self.set_name(name);
		self.set_static(is_static);
		self.set_asterisk(is_asterisk);
		self.custom_initialization();
	}

	/// Returns true if the specified name is qualified
	fn is_qualified(name: &java::lang::String) -> bool {
		return name != null & name.indexOf(".") >= 0;
	}

	/// Returns true if the specified name has an asterisk
	fn has_asterisk(name: &java::lang::String) -> bool {
		return name != null & name.endsWith("*");
	}

	/// Returns the name of the import.
	/// The name can have a qualifier.
	/// For example, the java.util.Map class would have a qualifier ‘java.util’ and an identifier ‘name’
	/// and the qualifier would have a qualifier ‘java’ and an identifier ‘util’ and so on.
	fn get_name_from_string(name: &mut java::lang::String) -> crate::com::github::javaparser::ast::expr::name::Name {
		if !crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::is_qualified(name) {
			return Name::new(name);
		}
		if crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::has_asterisk(name) {
			name = name.substring(0, name.length() - 2);
		}
		let last_separator: i32 = name.lastIndexOf(".");
		return Name::new(&crate::com::github::javaparser::ast::import_declaration::ImportDeclaration::get_name_from_string(&name.substring(0, last_separator)), &name.substring(last_separator + 1));
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_name::NodeWithName for ImportDeclaration {}

impl java::lang::Cloneable for ImportDeclaration {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for ImportDeclaration {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for ImportDeclaration {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for ImportDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for ImportDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for ImportDeclaration {}