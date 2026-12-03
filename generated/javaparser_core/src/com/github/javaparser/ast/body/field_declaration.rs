use crate::com::github::javaparser::ast::modifier::Keyword::STATIC;
use crate::com::github::javaparser::ast::node_list::NodeList::nodeList;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::modifier::Keyword;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr;
use crate::com::github::javaparser::ast::expr::assign_expr::Operator;
use crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
use crate::com::github::javaparser::ast::node_types::node_with_javadoc::NodeWithJavadoc;
use crate::com::github::javaparser::ast::node_types::node_with_variables::NodeWithVariables;
use crate::com::github::javaparser::ast::node_types::modifiers::node_with_access_modifiers::NodeWithAccessModifiers;
use crate::com::github::javaparser::ast::node_types::modifiers::node_with_final_modifier::NodeWithFinalModifier;
use crate::com::github::javaparser::ast::node_types::modifiers::node_with_static_modifier::NodeWithStaticModifier;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::ast::r#type::void_type::VoidType;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::field_declaration_meta_model::FieldDeclarationMetaModel;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::non_empty_property::NonEmptyProperty;
use crate::com::github::javaparser::resolution::resolvable::Resolvable;
use crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use java::util::Optional;
use java::util::function::Consumer;

/// The declaration of a field in a class. "private static int a=15*15;" in this example: {@code class X { private static
/// int a=15*15; }}
/// <br>All annotations preceding the type will be set on this object, not on the type.
/// JavaParser doesn't know if it they are applicable to the method or the type.
/// @author Julio Vilmar Gesser
pub trait FieldDeclaration: crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	/// Return the modifiers of this member declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn get_variables(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn set_modifiers(&mut self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
	fn set_variables(&mut self, variables: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
	/// Create a getter for this field, <b>will only work if this field declares only 1 identifier and if this field is
	/// already added to a ClassOrInterfaceDeclaration</b>
	/// @return the {@link MethodDeclaration} created
	/// @throws IllegalStateException if there is more than 1 variable identifier or if this field isn't attached to a
	/// class or enum
	fn create_getter(&self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
	/// Create a setter for this field, <b>will only work if this field declares only 1 identifier and if this field is
	/// already added to a ClassOrInterfaceDeclaration</b>
	/// @return the {@link MethodDeclaration} created
	/// @throws IllegalStateException if there is more than 1 variable identifier or if this field isn't attached to a
	/// class or enum
	fn create_setter(&self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
	fn is_transient(&self) -> bool;
	fn is_volatile(&self) -> bool;
	fn set_transient(&self, set: bool) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
	fn set_volatile(&self, set: bool) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
	/*
	     * Every field declaration in the body of an interface is implicitly public, static, and final.
	     */
	fn is_static(&self) -> bool;
	/*
	     * Every field declaration in the body of an interface is implicitly public, static, and final.
	     */
	fn is_final(&self) -> bool;
	/*
	     * Every field declaration in the body of an interface is implicitly public, static, and final.
	     */
	fn is_public(&self) -> bool;
	/*
	     * Returns true if the field is declared in an interface
	     */
	fn is_declared_in_interface(&self) -> bool;
	fn resolve(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
}

pub struct FieldDeclaration {
	base: crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration,
	modifiers: crate::com::github::javaparser::ast::node_list::NodeList,
	variables: crate::com::github::javaparser::ast::node_list::NodeList,
}

impl crate::com::github::javaparser::ast::node::Node for FieldDeclaration {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self) {}
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	fn create_default_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	fn create_default_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration { DefaultPrinterConfiguration::new() }
	/// This is a comment associated with this node.
	/// @return comment property
	fn get_comment(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.token_range) }
	fn set_token_range(&mut self, token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
		self.base.base.tokenRange = token_range;
		if token_range == null || !(token_range.get_begin().has_range() && token_range.get_end().has_range()) {
			self.base.base.range = null;
		} else {
			self.base.base.range = Range::new(token_range.get_begin().get_range().get().begin, token_range.get_end().get_range().get().end);
		}
		return self;
	}
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.base.range, range);
		self.base.base.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.base.comment == comment {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, self.base.base.comment, comment);
		if self.base.base.comment != null {
			self.base.base.comment.set_commented_node(null)?;
		}
		self.base.base.comment = comment;
		if comment != null {
			self.base.base.comment.set_commented_node(self)?;
		}
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&mut self, comment: &java::lang::String) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(LineComment::new(comment))? }
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&mut self, comment: &java::lang::String) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(BlockComment::new(comment))? }
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> java::lang::String {
		let printer: Printer = self.get_printer()?;
		if self.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = self.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
			if java::lang::instance_of::<ConfigurablePrinter>(printer) {
				let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
				let config: PrinterConfiguration = configurable_printer.get_configuration();
				if config != null {
					config.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter, &line_separator.as_raw_string()));
					configurable_printer.set_configuration(config);
				}
			}
		}
		return printer.print(self);
	}
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> java::lang::String {
		let printer: Printer = self.get_printer()?;
		if self.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = self.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
			if java::lang::instance_of::<ConfigurablePrinter>(printer) {
				let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
				let config: PrinterConfiguration = configurable_printer.get_configuration();
				if config != null {
					config.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter, &line_separator.as_raw_string()));
					configurable_printer.set_configuration(config);
				}
			}
		}
		return printer.print(self);
	}
	fn hash_code(&self) -> i32 { HashCodeVisitor::hash_code(self) }
	fn equals(&self, obj: &java::lang::Object) -> bool {
		if !(java::lang::instance_of::<Node>(obj)) {
			return false;
		}
		return EqualsVisitor::equals(self, obj as Node);
	}
	fn get_parent_node(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		let removed: bool = self.base.base.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, comment, null);
			comment.set_parent_node(null);
			self.base.base.orphan_comments.trimToSize();
		}
		return removed;
	}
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
	fn get_orphan_comments(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> java::util::List {
		let comments: List = LinkedList::new(self.base.base.orphan_comments);
		for child in self.get_child_nodes() {
			child.get_comment().ifPresent(comments::add);
			comments.addAll(&child.get_all_contained_comments());
		}
		return comments;
	}
	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	fn set_parent_node(&mut self, new_parent_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		if new_parent_node == self.base.base.parent_node {
			return self;
		}
		self.base.base.observers.forEach(|o| o.parent_change(self, self.base.base.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.base.base.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList = self.base.base.parent_node.childNodes;
			for i in 0..parent_child_nodes.size() {
				if parent_child_nodes.get(i) == self {
					parent_child_nodes.remove(i);
				}
			}
			parent_child_nodes.trimToSize();
		}
		self.base.base.parent_node = new_parent_node;
		// add to new parent, if any
		if self.base.base.parent_node != null {
			self.base.base.parent_node.childNodes.add(self);
		}
		return self;
	}
	fn set_as_parent_node_of(&self, child_node: &crate::com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class) { self.find_ancestor(java::lang::class_of::<CompilationUnit>()).if_present(|p| p.add_import(clazz)) }
	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_child_nodes_by_type<N>(&self, clazz: &java::lang::Class) -> java::util::List {
		let nodes: List = ArrayList::new();
		for child in self.get_child_nodes() {
			if clazz.isInstance(child) {
				nodes.add(&clazz.cast(child));
			}
			nodes.addAll(&child.get_child_nodes_by_type(clazz));
		}
		return nodes;
	}
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_nodes_by_type<N>(&self, clazz: &java::lang::Class) -> java::util::List { self.get_child_nodes_by_type(clazz) }
	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	fn get_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> M {
		if self.base.base.data == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		let value: M = self.base.base.data.get(key) as M;
		if value == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		return value;
	}
	/// Gets data for this node using the given key or returns an {@code Optional.empty()}.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @see DataKey
	fn find_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> java::util::Optional {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self) -> java::util::Set {
		if self.base.base.data == null {
			return java::util::Collections::emptySet();
		}
		return self.base.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &crate::com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.base.base.data == null {
			self.base.base.data = IdentityHashMap::new();
		}
		self.base.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.base.base.data == null {
			return false;
		}
		return self.base.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) {
		if self.base.base.data != null {
			self.base.base.data.remove(key);
		}
	}
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.remove(i);
				return true;
			}
		}
		for i in 0..self.variables.size() {
			if self.variables.get(i) == node {
				self.variables.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.set(i, replacement_node as Modifier)?;
				return true;
			}
		}
		for i in 0..self.variables.size() {
			if self.variables.get(i) == node {
				self.variables.set(i, replacement_node as VariableDeclarator)?;
				return true;
			}
		}
		return self.base.replace(node, replacement_node);
	}
	/// Forcibly removes this node from the AST.
	/// If it cannot be removed from the parent with remove(),
	/// it will try to remove its parent instead,
	/// until it finds a node that can be removed,
	/// or no parent can be found.
	/// <p>
	/// Since everything at CompilationUnit level is removable,
	/// this method will only (silently) fail when the node is in a detached AST fragment.
	fn remove_forced(&mut self) {
		if !self.remove() {
			self.get_parent_node().ifPresent(Node::remove);
		}
	}
	fn get_parent_node_for_children(&self) -> crate::com::github::javaparser::ast::node::Node { self }
	fn set_as_parent_node_of(&self, child_node: &crate::com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn notify_property_change<P>(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: P, new_value: P) { self.base.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.base.base.observers.remove(observer);
		self.base.base.observers.trimToSize();
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.observers.contains(observer) {
			self.base.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.observers.contains(observer) {
			self.base.base.observers.add(observer);
		}
	}
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) /* thrown(java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
		self.register(observer);
		self.get_child_nodes().forEach(|c| c.register_for_subtree(observer)?);
		for property in self.get_meta_model().get_all_property_meta_models() {
			if property.is_node_list() {
				let node_list: NodeList<?> = property.get_value(self)? as NodeList<?>;
				if node_list != null {
					node_list.register(observer);
				}
			}
		}
	}
	fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool { self.base.base.observers.contains(observer) }
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.remove(i);
				return true;
			}
		}
		for i in 0..self.variables.size() {
			if self.variables.get(i) == node {
				self.variables.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration { self.accept(CloneVisitor::new(), null) as FieldDeclaration }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::field_declaration_meta_model::FieldDeclarationMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::fieldDeclarationMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness { self.base.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.base.base.parsed = parsed;
		return self;
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.modifiers.size() {
			if self.modifiers.get(i) == node {
				self.modifiers.set(i, replacement_node as Modifier)?;
				return true;
			}
		}
		for i in 0..self.variables.size() {
			if self.variables.get(i) == node {
				self.variables.set(i, replacement_node as VariableDeclarator)?;
				return true;
			}
		}
		return self.base.replace(node, replacement_node);
	}
	/// Finds the root node of this AST by finding the topmost parent.
	fn find_root_node(&self) -> crate::com::github::javaparser::ast::node::Node {
		let mut n: Node = self;
		while n.get_parent_node().isPresent() {
			n = n.get_parent_node().get();
		}
		return n;
	}
	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	fn find_compilation_unit(&self) -> java::util::Optional {
		let root_node: Node = self.find_root_node();
		if java::lang::instance_of::<CompilationUnit>(root_node) {
			return Optional::of(root_node as CompilationUnit);
		}
		return Optional::empty();
	}
	fn get_line_ending_style_or_default(&self, default_line_separator: &crate::com::github::javaparser::utils::line_separator::LineSeparator) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
		if self.get_line_ending_style()?.is_standard_eol() {
			return self.get_line_ending_style()?;
		}
		return default_line_separator;
	}
	fn get_line_ending_style(&self) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
		let mut current: Node = self;
		// First check this node
		if current.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = current.get_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY)?;
			return line_separator;
		}
		// Then check parent/ancestor nodes
		while current.get_parent_node().isPresent() {
			current = current.get_parent_node().get();
			if current.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
				return current.get_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY)?;
			}
		}
		// Default to the system line separator if it's not already set within the parsed node/code.
		return crate::com::github::javaparser::utils::line_separator::LineSeparator::System;
	}
	fn get_symbol_resolver(&self) -> crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver { self.find_compilation_unit().map(|cu| {
		if cu.contains_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY) {
			return cu.get_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY)?;
		}
		return Err(IllegalStateException::new("Symbol resolution not configured: to configure consider setting a SymbolResolver in the ParserConfiguration"));
	}).orElseThrow(|| IllegalStateException::new("The node is not inserted in a CompilationUnit")) }
	fn tree_iterator(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::Iterator {
		match traversal {
			TreeTraversal::Breadthfirst => BreadthFirstIterator::new(self),
			TreeTraversal::Postorder => PostOrderIterator::new(self),
			TreeTraversal::Preorder => PreOrderIterator::new(self),
			TreeTraversal::DirectChildren => DirectChildrenIterator::new(self),
			TreeTraversal::Parents => ParentsVisitor::new(self),
			_ => {
				return Err(IllegalArgumentException::new("Unknown traversal choice."));
			}
		}
	}
	fn tree_iterable(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::lang::Iterable { || self.tree_iterator(traversal)? }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::stream::Stream { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::stream::Stream { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/*
	     * Find a node by a range. The search is performed on the current node and its children.
	     */
	fn find_by_range(&self, range: &crate::com::github::javaparser::range::Range) -> java::util::Optional {
		if self.is_phantom() {
			return Optional::empty();
		}
		if !self.has_range() {
			return Optional::empty();
		}
		if !self.get_range().get().contains(range) {
			return Optional::empty();
		}
		for child in self.get_child_nodes() {
			let found: Optional = child.find_by_range(range);
			if found.isPresent() {
				return found;
			}
		}
		return Optional::of(self);
	}
	/// Determines whether this node is an ancestor of the given node. A node is <i>not</i> an ancestor of itself.
	/// @param descendant the node for which to determine whether it has this node as an ancestor.
	/// @return {@code true} if this node is an ancestor of the given node, and {@code false} otherwise.
	/// @see HasParentNode#isDescendantOf(Node)
	fn is_ancestor_of(&self, descendant: &crate::com::github::javaparser::ast::node::Node) -> bool { self != descendant && self.find_first(java::lang::class_of::<Node>(), |n| n == descendant)?.isPresent() }
	/*
	     * Returns true if the node has an (optional) scope expression eg. method calls (object.method())
	     */
	fn has_scope(&self) -> bool { (java::lang::class_of::<NodeWithOptionalScope>().isAssignableFrom(&self.getClass()) && (self as NodeWithOptionalScope).get_scope().isPresent()) || (java::lang::class_of::<NodeWithScope>().isAssignableFrom(&self.getClass()) && (self as NodeWithScope).get_scope() != null) }
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self) -> bool { self.is_phantom(self)? }
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self) -> bool { self.is_phantom(self)? }
	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(&self, node: &crate::com::github::javaparser::ast::node::Node, levels: i32) -> bool { node.get_parent_node().isPresent() && (self.is_phantom(&node.get_parent_node().get())? || self.in_phantom_node(&node.get_parent_node().get(), levels - 1)?) }
}

impl crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration for FieldDeclaration {
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.base.annotations }
	fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(annotations)?;
		if annotations == self.base.annotations {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Annotations, self.base.annotations, annotations);
		if self.base.annotations != null {
			self.base.annotations.set_parent_node(null);
		}
		self.base.annotations = annotations;
		self.set_as_parent_node_of(annotations);
		return self as T;
	}
	fn is_annotation_declaration(&self) -> bool { false }
	fn as_annotation_declaration(&self) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_annotation_member_declaration(&self) -> bool { false }
	fn as_annotation_member_declaration(&self) -> crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationMemberDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_callable_declaration(&self) -> bool { false }
	fn as_callable_declaration(&self) -> crate::com::github::javaparser::ast::body::callable_declaration::CallableDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CallableDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_class_or_interface_declaration(&self) -> bool { false }
	fn as_class_or_interface_declaration(&self) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ClassOrInterfaceDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_constructor_declaration(&self) -> bool { false }
	fn as_constructor_declaration(&self) -> crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ConstructorDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_compact_constructor_declaration(&self) -> bool { false }
	fn as_compact_constructor_declaration(&self) -> crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CompactConstructorDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enum_constant_declaration(&self) -> bool { false }
	fn as_enum_constant_declaration(&self) -> crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnumConstantDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enum_declaration(&self) -> bool { false }
	fn as_enum_declaration(&self) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnumDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_field_declaration(&self) -> bool { true }
	fn as_field_declaration(&self) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration { self }
	fn is_initializer_declaration(&self) -> bool { false }
	fn as_initializer_declaration(&self) -> crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not InitializerDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_declaration(&self) -> bool { false }
	fn as_method_declaration(&self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_type_declaration(&self) -> bool { false }
	fn as_type_declaration(&self) -> crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypeDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_annotation_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_annotation_member_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_callable_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_class_or_interface_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_constructor_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_enum_constant_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_enum_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_field_declaration(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_initializer_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_method_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_type_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_record_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_compact_constructor_declaration(&self, action: &java::util::function::Consumer) {}
	fn to_annotation_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_annotation_member_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_callable_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_class_or_interface_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_constructor_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_enum_constant_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_enum_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_field_declaration(&self) -> java::util::Optional { Optional::of(self) }
	fn to_initializer_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_method_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_type_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn is_record_declaration(&self) -> bool { false }
	fn as_record_declaration(&self) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not RecordDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_record_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_compact_constructor_declaration(&self) -> java::util::Optional { Optional::empty() }
}

impl crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration for FieldDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	/// Return the modifiers of this member declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.modifiers }
	fn get_variables(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.variables }
	fn set_modifiers(&mut self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(modifiers)?;
		if modifiers == self.modifiers {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Modifiers, self.modifiers, modifiers);
		if self.modifiers != null {
			self.modifiers.set_parent_node(null);
		}
		self.modifiers = modifiers;
		self.set_as_parent_node_of(modifiers);
		return self;
	}
	fn set_variables(&mut self, variables: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(variables)?;
		if variables == self.variables {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Variables, self.variables, variables);
		if self.variables != null {
			self.variables.set_parent_node(null);
		}
		self.variables = variables;
		self.set_as_parent_node_of(variables);
		return self;
	}
	/// Create a getter for this field, <b>will only work if this field declares only 1 identifier and if this field is
	/// already added to a ClassOrInterfaceDeclaration</b>
	/// @return the {@link MethodDeclaration} created
	/// @throws IllegalStateException if there is more than 1 variable identifier or if this field isn't attached to a
	/// class or enum
	fn create_getter(&self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		if self.get_variables().size() != 1 {
			return Err(IllegalStateException::new("You can use this only when the field declares only 1 variable name"));
		}
		let parent_class: Optional = self.find_ancestor(java::lang::class_of::<ClassOrInterfaceDeclaration>());
		let parent_enum: Optional = self.find_ancestor(java::lang::class_of::<EnumDeclaration>());
		if !(parent_class.isPresent() || parent_enum.isPresent()) || (parent_class.isPresent() && parent_class.get().is_interface()) {
			return Err(IllegalStateException::new("You can use this only when the field is attached to a class or an enum"));
		}
		let variable: VariableDeclarator = self.get_variable(0);
		let field_name: String = variable.get_name_as_string();
		let field_name_upper: String = field_name.toUpperCase().substring(0, 1) + field_name.substring(1, &field_name.length());
		/* final */ let mut getter: MethodDeclaration;
		getter = parent_class.map(|clazz| clazz.add_method("get" + field_name_upper, crate::com::github::javaparser::ast::modifier::Keyword::Public)).orElseGet(|| parent_enum.get().add_method("get" + field_name_upper, crate::com::github::javaparser::ast::modifier::Keyword::Public));
		getter.set_type(&variable.get_type());
		let block_stmt: BlockStmt = BlockStmt::new();
		getter.set_body(block_stmt);
		block_stmt.add_statement(ReturnStmt::new(field_name));
		return getter;
	}
	/// Create a setter for this field, <b>will only work if this field declares only 1 identifier and if this field is
	/// already added to a ClassOrInterfaceDeclaration</b>
	/// @return the {@link MethodDeclaration} created
	/// @throws IllegalStateException if there is more than 1 variable identifier or if this field isn't attached to a
	/// class or enum
	fn create_setter(&self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		if self.get_variables().size() != 1 {
			return Err(IllegalStateException::new("You can use this only when the field declares only 1 variable name"));
		}
		let parent_class: Optional = self.find_ancestor(java::lang::class_of::<ClassOrInterfaceDeclaration>());
		let parent_enum: Optional = self.find_ancestor(java::lang::class_of::<EnumDeclaration>());
		if !(parent_class.isPresent() || parent_enum.isPresent()) || (parent_class.isPresent() && parent_class.get().is_interface()) {
			return Err(IllegalStateException::new("You can use this only when the field is attached to a class or an enum"));
		}
		let variable: VariableDeclarator = self.get_variable(0);
		let field_name: String = variable.get_name_as_string();
		let field_name_upper: String = field_name.toUpperCase().substring(0, 1) + field_name.substring(1, &field_name.length());
		/* final */ let mut setter: MethodDeclaration;
		setter = parent_class.map(|clazz| clazz.add_method("set" + field_name_upper, crate::com::github::javaparser::ast::modifier::Keyword::Public)).orElseGet(|| parent_enum.get().add_method("set" + field_name_upper, crate::com::github::javaparser::ast::modifier::Keyword::Public));
		setter.set_type(VoidType::new());
		setter.get_parameters().add(Parameter::new(&variable.get_type(), field_name));
		let block_stmt2: BlockStmt = BlockStmt::new();
		setter.set_body(block_stmt2);
		block_stmt2.add_statement(AssignExpr::new(NameExpr::new("this." + field_name), NameExpr::new(field_name), crate::com::github::javaparser::ast::expr::assign_expr::Operator::Assign));
		return setter;
	}
	fn is_transient(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Transient) }
	fn is_volatile(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Volatile) }
	fn set_transient(&self, set: bool) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration { self.set_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Transient, set) }
	fn set_volatile(&self, set: bool) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration { self.set_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Volatile, set) }
	/*
	     * Every field declaration in the body of an interface is implicitly public, static, and final.
	     */
	fn is_static(&self) -> bool { self.has_modifier(Keyword::Static) || self.is_declared_in_interface() }
	/*
	     * Every field declaration in the body of an interface is implicitly public, static, and final.
	     */
	fn is_final(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Final) || self.is_declared_in_interface() }
	/*
	     * Every field declaration in the body of an interface is implicitly public, static, and final.
	     */
	fn is_public(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Public) || self.is_declared_in_interface() }
	/*
	     * Returns true if the field is declared in an interface
	     */
	fn is_declared_in_interface(&self) -> bool {
		let parent_type: Optional = self.find_ancestor(java::lang::class_of::<TypeDeclaration>());
		return parent_type.filter(BodyDeclaration::isClassOrInterfaceDeclaration).map(BodyDeclaration::asClassOrInterfaceDeclaration).map(ClassOrInterfaceDeclaration::isInterface).orElse(false);
	}
	fn resolve(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration { self.get_symbol_resolver().resolve_declaration(self, java::lang::class_of::<ResolvedFieldDeclaration>()) }
}

impl FieldDeclaration {
	pub fn new() -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut self_ = FieldDeclaration::new(null, NodeList::new(), NodeList::new(), NodeList::new());
		self_
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, variable: &crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut self_ = FieldDeclaration::new(null, modifiers, NodeList::new(), &crate::com::github::javaparser::ast::node_list::NodeList::node_list(variable));
		self_
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, variables: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut self_ = FieldDeclaration::new(null, modifiers, NodeList::new(), variables);
		self_
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, variables: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut self_ = FieldDeclaration::new(null, modifiers, annotations, variables);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, variables: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut self_ = FieldDeclaration {
			base: BodyDeclaration::new(token_range, annotations),
			modifiers: null,
			variables: null,
		};

		self_.set_modifiers(modifiers);
		self_.set_variables(variables);
		self_.custom_initialization();
		self_
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String) /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut self_ = FieldDeclaration::new(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(modifiers)?, VariableDeclarator::new(r#type, &crate::com::github::javaparser::utils::utils::Utils::assert_not_null(name)?));
		self_
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_javadoc::NodeWithJavadoc for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_variables::NodeWithVariables for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_access_modifiers::NodeWithAccessModifiers for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_public_modifier::NodeWithPublicModifier for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_private_modifier::NodeWithPrivateModifier for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_protected_modifier::NodeWithProtectedModifier for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_static_modifier::NodeWithStaticModifier for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_final_modifier::NodeWithFinalModifier for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for FieldDeclaration {}

impl crate::com::github::javaparser::resolution::resolvable::Resolvable for FieldDeclaration {}

impl java::lang::Cloneable for FieldDeclaration {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for FieldDeclaration {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for FieldDeclaration {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for FieldDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for FieldDeclaration {}