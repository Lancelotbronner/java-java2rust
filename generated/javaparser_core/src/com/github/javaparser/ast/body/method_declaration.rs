use crate::com::github::javaparser::ast::body::*;
use java::lang::*;
use crate::com::github::javaparser::ast::modifier::Keyword::PUBLIC;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::*;
use crate::com::github::javaparser::ast::modifier::Keyword;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node_types::modifiers::*;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::method_declaration_meta_model::MethodDeclarationMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::resolution::resolvable::Resolvable;
use crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use java::util::Arrays;
use java::util::Optional;
use java::util::function::Consumer;

/// A method declaration. "public int abc() {return 1;}" in this example: {@code class X { public int abc() {return 1;}
/// }}
/// <p>
/// <br>All annotations preceding the return type will be set on this object, not on the return type.
/// JavaParser doesn't know if it they are applicable to the method or the type.
/// @author Julio Vilmar Gesser
pub trait MethodDeclaration: CallableDeclaration {
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &VoidVisitor, arg: A);
	fn get_body(&self) -> Optional;
	/// Sets the body
	/// @param body the body, can be null
	/// @return this, the MethodDeclaration
	fn set_body(&mut self, body: &BlockStmt) -> MethodDeclaration;
	fn get_type(&self) -> Type;
	fn set_type(&mut self, r#type: &Type) -> MethodDeclaration;
	/// The declaration returned has this schema:
	/// <p>
	/// [accessSpecifier] [static] [abstract] [final] [native]
	/// [synchronized] returnType methodName ([paramType [paramName]])
	/// [throws exceptionsList]
	/// @return method declaration as String
	fn get_declaration_as_string(&self, including_modifiers: bool, including_throws: bool, including_parameter_name: bool) -> String;
	/*
	     * Returns the method descriptor (https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-4.html#jvms-4.3.3)
	     * The method descriptor for the method: {@code Object m(int i, double d, Thread t) {...}}
	     * is {@code (IDLjava/lang/Thread;)Ljava/lang/Object;}
	     * Note that the internal forms of the binary names of Thread and Object are used.
	     */
	fn to_descriptor(&self) -> String;
	/*
	     * A method in the body of an interface may be declared public or private
	     * (§6.6). If no access modifier is given, the method is implicitly public.
	     * https://docs.oracle.com/javase/specs/jls/se9/html/jls-9.html#jls-9.4
	     */
	fn is_public(&self) -> bool;
	fn is_implicitly_public(&self) -> bool;
	/*
	     * An interface method lacking a private, default, or static modifier is implicitly abstract.
	     * https://docs.oracle.com/javase/specs/jls/se9/html/jls-9.html#jls-9.4
	     */
	fn is_abstract(&self) -> bool;
	fn is_implicitly_abstract(&self) -> bool;
	fn is_native(&self) -> bool;
	fn is_synchronized(&self) -> bool;
	fn is_default(&self) -> bool;
	fn set_native(&self, set: bool) -> MethodDeclaration;
	fn set_synchronized(&self, set: bool) -> MethodDeclaration;
	fn set_default(&self, set: bool) -> MethodDeclaration;
	fn remove_body(&mut self) -> MethodDeclaration;
	fn resolve(&self) -> ResolvedMethodDeclaration;
}

pub struct MethodDeclaration {
	base: CallableDeclaration,
	r#type: Type,
	body: BlockStmt,
}

impl Node for MethodDeclaration {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self) {}
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	fn create_default_printer(&self) -> Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	fn create_default_printer(&self) -> Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self) -> PrinterConfiguration { DefaultPrinterConfiguration::new() }
	/// This is a comment associated with this node.
	/// @return comment property
	fn get_comment(&self) -> Optional { Optional::ofNullable(self.base.base.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> Optional { Optional::ofNullable(self.base.base.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> Optional { Optional::ofNullable(self.base.base.base.token_range) }
	fn set_token_range(&mut self, token_range: &TokenRange) -> Node {
		self.base.base.base.tokenRange = token_range;
		if token_range == null || !(token_range.get_begin().has_range() && token_range.get_end().has_range()) {
			self.base.base.base.range = null;
		} else {
			self.base.base.base.range = Range::new(token_range.get_begin().get_range().get().begin, token_range.get_end().get_range().get().end);
		}
		return self;
	}
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: &Range) -> Node {
		if self.base.base.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.base.base.range, range);
		self.base.base.base.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &Comment) -> Node {
		if self.base.base.base.comment == comment {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, self.base.base.base.comment, comment);
		if self.base.base.base.comment != null {
			self.base.base.base.comment.set_commented_node(null)?;
		}
		self.base.base.base.comment = comment;
		if comment != null {
			self.base.base.base.comment.set_commented_node(self)?;
		}
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&mut self, comment: &String) -> Node { self.set_comment(LineComment::new(comment))? }
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&mut self, comment: &String) -> Node { self.set_comment(BlockComment::new(comment))? }
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> String {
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
	fn to_string(&self) -> String {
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
	fn equals(&self, obj: &Object) -> bool {
		if !(java::lang::instance_of::<Node>(obj)) {
			return false;
		}
		return EqualsVisitor::equals(self, obj as Node);
	}
	fn get_parent_node(&self) -> Optional { Optional::ofNullable(self.base.base.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> List { Collections::unmodifiableList(self.base.base.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.base.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &Comment) -> bool {
		let removed: bool = self.base.base.base.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, comment, null);
			comment.set_parent_node(null);
			self.base.base.base.orphan_comments.trimToSize();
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
	fn get_orphan_comments(&self) -> List { Collections::unmodifiableList(self.base.base.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> List {
		let comments: List = LinkedList::new(self.base.base.base.orphan_comments);
		for child in self.get_child_nodes() {
			child.get_comment().ifPresent(comments::add);
			comments.addAll(&child.get_all_contained_comments());
		}
		return comments;
	}
	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	fn set_parent_node(&mut self, new_parent_node: &Node) -> Node {
		if new_parent_node == self.base.base.base.parent_node {
			return self;
		}
		self.base.base.base.observers.forEach(|o| o.parent_change(self, self.base.base.base.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.base.base.base.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList = self.base.base.base.parent_node.childNodes;
			for i in 0..parent_child_nodes.size() {
				if parent_child_nodes.get(i) == self {
					parent_child_nodes.remove(i);
				}
			}
			parent_child_nodes.trimToSize();
		}
		self.base.base.base.parent_node = new_parent_node;
		// add to new parent, if any
		if self.base.base.base.parent_node != null {
			self.base.base.base.parent_node.childNodes.add(self);
		}
		return self;
	}
	fn set_as_parent_node_of(&self, child_node: &Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn try_add_import_to_parent_compilation_unit(&self, clazz: &Class) { self.find_ancestor(java::lang::class_of::<CompilationUnit>()).if_present(|p| p.add_import(clazz)) }
	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_child_nodes_by_type<N>(&self, clazz: &Class) -> List {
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
	fn get_nodes_by_type<N>(&self, clazz: &Class) -> List { self.get_child_nodes_by_type(clazz) }
	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	fn get_data<M>(&self, key: &DataKey) -> M {
		if self.base.base.base.data == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		let value: M = self.base.base.base.data.get(key) as M;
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
	fn find_data<M>(&self, key: &DataKey) -> Optional {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self) -> Set {
		if self.base.base.base.data == null {
			return Collections::emptySet();
		}
		return self.base.base.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &DataKey, object: M) {
		if self.base.base.base.data == null {
			self.base.base.base.data = IdentityHashMap::new();
		}
		self.base.base.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &DataKey) -> bool {
		if self.base.base.base.data == null {
			return false;
		}
		return self.base.base.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &DataKey) {
		if self.base.base.base.data != null {
			self.base.base.base.data.remove(key);
		}
	}
	fn remove(&mut self, node: &Node) -> bool {
		if node == null {
			return false;
		}
		if self.body != null {
			if node == self.body {
				self.remove_body();
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &Node, replacement_node: &Node) -> bool {
		if node == null {
			return false;
		}
		if self.body != null {
			if node == self.body {
				self.set_body(replacement_node as BlockStmt);
				return true;
			}
		}
		if node == self.r#type {
			self.set_type(replacement_node as Type)?;
			return true;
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
	fn get_parent_node_for_children(&self) -> Node { self }
	fn set_as_parent_node_of(&self, child_node: &Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn notify_property_change<P>(&self, property: &ObservableProperty, old_value: P, new_value: P) { self.base.base.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &AstObserver) {
		self.base.base.base.observers.remove(observer);
		self.base.base.base.observers.trimToSize();
	}
	fn register(&self, observer: &AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.base.observers.contains(observer) {
			self.base.base.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.base.observers.contains(observer) {
			self.base.base.base.observers.add(observer);
		}
	}
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: &AstObserver) /* thrown(java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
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
	fn is_registered(&self, observer: &AstObserver) -> bool { self.base.base.base.observers.contains(observer) }
	fn remove(&mut self, node: &Node) -> bool {
		if node == null {
			return false;
		}
		if self.body != null {
			if node == self.body {
				self.remove_body();
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> MethodDeclaration { self.accept(CloneVisitor::new(), null) as MethodDeclaration }
	fn get_meta_model(&self) -> MethodDeclarationMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::methodDeclarationMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> Parsedness { self.base.base.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &Parsedness) -> Node {
		self.base.base.base.parsed = parsed;
		return self;
	}
	fn replace(&mut self, node: &Node, replacement_node: &Node) -> bool {
		if node == null {
			return false;
		}
		if self.body != null {
			if node == self.body {
				self.set_body(replacement_node as BlockStmt);
				return true;
			}
		}
		if node == self.r#type {
			self.set_type(replacement_node as Type)?;
			return true;
		}
		return self.base.replace(node, replacement_node);
	}
	/// Finds the root node of this AST by finding the topmost parent.
	fn find_root_node(&self) -> Node {
		let mut n: Node = self;
		while n.get_parent_node().isPresent() {
			n = n.get_parent_node().get();
		}
		return n;
	}
	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	fn find_compilation_unit(&self) -> Optional {
		let root_node: Node = self.find_root_node();
		if java::lang::instance_of::<CompilationUnit>(root_node) {
			return Optional::of(root_node as CompilationUnit);
		}
		return Optional::empty();
	}
	fn get_line_ending_style_or_default(&self, default_line_separator: &LineSeparator) -> LineSeparator {
		if self.get_line_ending_style()?.is_standard_eol() {
			return self.get_line_ending_style()?;
		}
		return default_line_separator;
	}
	fn get_line_ending_style(&self) -> LineSeparator {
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
	fn get_symbol_resolver(&self) -> SymbolResolver { self.find_compilation_unit().map(|cu| {
		if cu.contains_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY) {
			return cu.get_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY)?;
		}
		return Err(IllegalStateException::new("Symbol resolution not configured: to configure consider setting a SymbolResolver in the ParserConfiguration"));
	}).orElseThrow(|| IllegalStateException::new("The node is not inserted in a CompilationUnit")) }
	fn tree_iterator(&self, traversal: &TreeTraversal) -> Iterator {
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
	fn tree_iterable(&self, traversal: &TreeTraversal) -> Iterable { || self.tree_iterator(traversal)? }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &TreeTraversal) -> Stream { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &TreeTraversal) -> Stream { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &TreeTraversal, consumer: &Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &TreeTraversal, consumer: &Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &TreeTraversal, consumer: &Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &Class) -> List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &Class) -> List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &Class) -> List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &TreeTraversal, consumer: &Function) -> Optional {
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
	fn find_first<T>(&self, traversal: &TreeTraversal, consumer: &Function) -> Optional {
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
	fn find_first<T>(&self, traversal: &TreeTraversal, consumer: &Function) -> Optional {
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
	fn find_by_range(&self, range: &Range) -> Optional {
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
	fn is_ancestor_of(&self, descendant: &Node) -> bool { self != descendant && self.find_first(java::lang::class_of::<Node>(), |n| n == descendant)?.isPresent() }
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
	fn in_phantom_node(&self, node: &Node, levels: i32) -> bool { node.get_parent_node().isPresent() && (self.is_phantom(&node.get_parent_node().get())? || self.in_phantom_node(&node.get_parent_node().get(), levels - 1)?) }
}

impl BodyDeclaration for MethodDeclaration {
	fn get_annotations(&self) -> NodeList { self.base.base.annotations }
	fn set_annotations(&mut self, annotations: &NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(annotations)?;
		if annotations == self.base.base.annotations {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Annotations, self.base.base.annotations, annotations);
		if self.base.base.annotations != null {
			self.base.base.annotations.set_parent_node(null);
		}
		self.base.base.annotations = annotations;
		self.set_as_parent_node_of(annotations);
		return self as T;
	}
	fn is_annotation_declaration(&self) -> bool { false }
	fn as_annotation_declaration(&self) -> AnnotationDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_annotation_member_declaration(&self) -> bool { false }
	fn as_annotation_member_declaration(&self) -> AnnotationMemberDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationMemberDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_callable_declaration(&self) -> bool { true }
	fn as_callable_declaration(&self) -> CallableDeclaration { self }
	fn is_class_or_interface_declaration(&self) -> bool { false }
	fn as_class_or_interface_declaration(&self) -> ClassOrInterfaceDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ClassOrInterfaceDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_constructor_declaration(&self) -> bool { false }
	fn as_constructor_declaration(&self) -> ConstructorDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ConstructorDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_compact_constructor_declaration(&self) -> bool { false }
	fn as_compact_constructor_declaration(&self) -> CompactConstructorDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CompactConstructorDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enum_constant_declaration(&self) -> bool { false }
	fn as_enum_constant_declaration(&self) -> EnumConstantDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnumConstantDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enum_declaration(&self) -> bool { false }
	fn as_enum_declaration(&self) -> EnumDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnumDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_field_declaration(&self) -> bool { false }
	fn as_field_declaration(&self) -> FieldDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not FieldDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_initializer_declaration(&self) -> bool { false }
	fn as_initializer_declaration(&self) -> InitializerDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not InitializerDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_declaration(&self) -> bool { true }
	fn as_method_declaration(&self) -> MethodDeclaration { self }
	fn is_type_declaration(&self) -> bool { false }
	fn as_type_declaration(&self) -> TypeDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypeDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_annotation_declaration(&self, action: &Consumer) {}
	fn if_annotation_member_declaration(&self, action: &Consumer) {}
	fn if_callable_declaration(&self, action: &Consumer) { action.accept(self) }
	fn if_class_or_interface_declaration(&self, action: &Consumer) {}
	fn if_constructor_declaration(&self, action: &Consumer) {}
	fn if_enum_constant_declaration(&self, action: &Consumer) {}
	fn if_enum_declaration(&self, action: &Consumer) {}
	fn if_field_declaration(&self, action: &Consumer) {}
	fn if_initializer_declaration(&self, action: &Consumer) {}
	fn if_method_declaration(&self, action: &Consumer) { action.accept(self) }
	fn if_type_declaration(&self, action: &Consumer) {}
	fn if_record_declaration(&self, action: &Consumer) {}
	fn if_compact_constructor_declaration(&self, action: &Consumer) {}
	fn to_annotation_declaration(&self) -> Optional { Optional::empty() }
	fn to_annotation_member_declaration(&self) -> Optional { Optional::empty() }
	fn to_callable_declaration(&self) -> Optional { Optional::of(self) }
	fn to_class_or_interface_declaration(&self) -> Optional { Optional::empty() }
	fn to_constructor_declaration(&self) -> Optional { Optional::empty() }
	fn to_enum_constant_declaration(&self) -> Optional { Optional::empty() }
	fn to_enum_declaration(&self) -> Optional { Optional::empty() }
	fn to_field_declaration(&self) -> Optional { Optional::empty() }
	fn to_initializer_declaration(&self) -> Optional { Optional::empty() }
	fn to_method_declaration(&self) -> Optional { Optional::of(self) }
	fn to_type_declaration(&self) -> Optional { Optional::empty() }
	fn is_record_declaration(&self) -> bool { false }
	fn as_record_declaration(&self) -> RecordDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not RecordDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_record_declaration(&self) -> Optional { Optional::empty() }
	fn to_compact_constructor_declaration(&self) -> Optional { Optional::empty() }
}

impl CallableDeclaration for MethodDeclaration {
	/// Return the modifiers of this member declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> NodeList { self.base.modifiers }
	fn set_modifiers(&mut self, modifiers: &NodeList) -> MethodDeclaration { self.base.set_modifiers(modifiers)? }
	fn get_name(&self) -> SimpleName { self.base.name }
	fn set_name(&mut self, name: &SimpleName) -> MethodDeclaration { self.base.set_name(name)? }
	fn get_parameters(&self) -> NodeList { self.base.parameters }
	fn set_parameters(&mut self, parameters: &NodeList) -> MethodDeclaration { self.base.set_parameters(parameters)? }
	fn get_thrown_exceptions(&self) -> NodeList { self.base.thrown_exceptions }
	fn set_thrown_exceptions(&mut self, thrown_exceptions: &NodeList) -> MethodDeclaration { self.base.set_thrown_exceptions(thrown_exceptions)? }
	fn get_type_parameters(&self) -> NodeList { self.base.type_parameters }
	fn set_type_parameters(&mut self, type_parameters: &NodeList) -> MethodDeclaration { self.base.set_type_parameters(type_parameters)? }
	fn append_throws_if_requested(&self, including_throws: bool) -> String {
		let sb: StringBuilder = StringBuilder::new();
		if including_throws {
			let mut first_throw: bool = true;
			for thr in self.get_thrown_exceptions() {
				if first_throw {
					first_throw = false;
					sb.append(" throws ");
				} else {
					sb.append(", ");
				}
				sb.append(&thr.to_string(crate::com::github::javaparser::ast::node::prettyPrinterNoCommentsConfiguration)?);
			}
		}
		return sb.toString();
	}
	fn get_signature(&self) -> Signature { Signature::new(&self.get_name().get_identifier(), &self.get_parameters().stream().map(self::getTypeWithVarargsAsArray).map(self::stripGenerics).map(self::stripAnnotations).collect(&java::util::stream::Collectors::toList())) }
	fn strip_annotations(&self, r#type: &Type) -> Type {
		if java::lang::instance_of::<NodeWithAnnotations>(r#type) {
			(r#type as NodeWithAnnotations).set_annotations(NodeList::new());
		}
		return r#type;
	}
	fn strip_generics(&self, r#type: &Type) -> Type {
		if java::lang::instance_of::<NodeWithTypeArguments>(r#type) {
			(r#type as NodeWithTypeArguments).set_type_arguments(null as NodeList<Type>);
		}
		return r#type;
	}
	fn get_type_with_varargs_as_array(&self, p: &Parameter) -> Type {
		/*  A signature includes the varargs ellipsis.
	        This is a field on parameter which we lose when we only get the type,
	        so we represent it as an additional [] on the type. */
		let mut t: Type = p.get_type().clone();
		if p.is_var_args() {
			t = ArrayType::new(t);
		}
		return t;
	}
	fn get_receiver_parameter(&self) -> Optional { Optional::ofNullable(self.base.receiver_parameter) }
	fn set_receiver_parameter(&mut self, receiver_parameter: &ReceiverParameter) -> T {
		if receiver_parameter == self.base.receiverParameter {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ReceiverParameter, self.base.receiverParameter, receiver_parameter);
		if self.base.receiverParameter != null {
			self.base.receiverParameter.set_parent_node(null);
		}
		self.base.receiverParameter = receiver_parameter;
		self.set_as_parent_node_of(receiver_parameter);
		return self as T;
	}
	fn remove_receiver_parameter(&mut self) -> CallableDeclaration { self.set_receiver_parameter(null as ReceiverParameter) }
	/*
	     * Returns true if the method has a variable number of arguments
	     */
	fn is_variable_arity_method(&self) -> bool { self.get_parameters().size() > 0 && self.get_parameters().get_last().get().is_var_args() }
	/*
	     * Returns true if the method has a fixed number of arguments
	     */
	fn is_fixed_arity_method(&self) -> bool { !self.is_variable_arity_method() }
}

impl MethodDeclaration for MethodDeclaration {
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_body(&self) -> Optional { Optional::ofNullable(self.body) }
	/// Sets the body
	/// @param body the body, can be null
	/// @return this, the MethodDeclaration
	fn set_body(&mut self, body: &BlockStmt) -> MethodDeclaration {
		if body == self.body {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Body, self.body, body);
		if self.body != null {
			self.body.set_parent_node(null);
		}
		self.body = body;
		self.set_as_parent_node_of(body);
		return self;
	}
	fn get_type(&self) -> Type { self.r#type }
	fn set_type(&mut self, r#type: &Type) -> MethodDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(r#type)?;
		if r#type == self.type {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Type, self.type, r#type);
		if self.type != null {
			self.type.set_parent_node(null);
		}
		self.type = r#type;
		self.set_as_parent_node_of(r#type);
		return self;
	}
	/// The declaration returned has this schema:
	/// <p>
	/// [accessSpecifier] [static] [abstract] [final] [native]
	/// [synchronized] returnType methodName ([paramType [paramName]])
	/// [throws exceptionsList]
	/// @return method declaration as String
	fn get_declaration_as_string(&self, including_modifiers: bool, including_throws: bool, including_parameter_name: bool) -> String {
		let sb: StringBuilder = StringBuilder::new();
		if including_modifiers {
			let access_specifier: AccessSpecifier = self.get_access_specifier();
			sb.append(&access_specifier.as_string()).append(" ");
			if self.is_static() {
				sb.append("static ");
			}
			if self.is_abstract() {
				sb.append("abstract ");
			}
			if self.is_final() {
				sb.append("final ");
			}
			if self.is_native() {
				sb.append("native ");
			}
			if self.is_synchronized() {
				sb.append("synchronized ");
			}
		}
		sb.append(&self.get_type().to_string(crate::com::github::javaparser::ast::node::prettyPrinterNoCommentsConfiguration));
		sb.append(" ");
		sb.append(&self.get_name().to_string(crate::com::github::javaparser::ast::node::prettyPrinterNoCommentsConfiguration));
		sb.append("(");
		let mut first_param: bool = true;
		for param in self.get_parameters() {
			if first_param {
				first_param = false;
			} else {
				sb.append(", ");
			}
			if including_parameter_name {
				sb.append(&param.to_string(crate::com::github::javaparser::ast::node::prettyPrinterNoCommentsConfiguration));
			} else {
				sb.append(&param.get_type().to_string(crate::com::github::javaparser::ast::node::prettyPrinterNoCommentsConfiguration));
				if param.is_var_args() {
					sb.append("...");
				}
			}
		}
		sb.append(")");
		sb.append(&self.append_throws_if_requested(including_throws));
		return sb.toString();
	}
	/*
	     * Returns the method descriptor (https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-4.html#jvms-4.3.3)
	     * The method descriptor for the method: {@code Object m(int i, double d, Thread t) {...}}
	     * is {@code (IDLjava/lang/Thread;)Ljava/lang/Object;}
	     * Note that the internal forms of the binary names of Thread and Object are used.
	     */
	fn to_descriptor(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append("(");
		for i in 0..self.get_parameters().size() {
			sb.append(&self.get_parameter(i).get_type().to_descriptor());
		}
		sb.append(")");
		sb.append(&self.get_type().to_descriptor());
		return sb.toString();
	}
	/*
	     * A method in the body of an interface may be declared public or private
	     * (§6.6). If no access modifier is given, the method is implicitly public.
	     * https://docs.oracle.com/javase/specs/jls/se9/html/jls-9.html#jls-9.4
	     */
	fn is_public(&self) -> bool { self.has_modifier(Keyword::Public) || self.is_implicitly_public() }
	fn is_implicitly_public(&self) -> bool { self.get_access_specifier() == crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::None && self.has_parent_node() && java::lang::instance_of::<ClassOrInterfaceDeclaration>(self.get_parent_node().get()) && (self.get_parent_node().get() as ClassOrInterfaceDeclaration).is_interface() }
	/*
	     * An interface method lacking a private, default, or static modifier is implicitly abstract.
	     * https://docs.oracle.com/javase/specs/jls/se9/html/jls-9.html#jls-9.4
	     */
	fn is_abstract(&self) -> bool { self.base.is_abstract() || self.is_implicitly_abstract() }
	fn is_implicitly_abstract(&self) -> bool { self.has_parent_node() && java::lang::instance_of::<ClassOrInterfaceDeclaration>(self.get_parent_node().get()) && (self.get_parent_node().get() as ClassOrInterfaceDeclaration).is_interface() && Arrays::asList(crate::com::github::javaparser::ast::modifier::Keyword::Static, crate::com::github::javaparser::ast::modifier::Keyword::Default, crate::com::github::javaparser::ast::modifier::Keyword::Private).stream().noneMatch(|modifier| self.has_modifier(modifier)) }
	fn is_native(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Native) }
	fn is_synchronized(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Synchronized) }
	fn is_default(&self) -> bool { self.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Default) }
	fn set_native(&self, set: bool) -> MethodDeclaration { self.set_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Native, set) }
	fn set_synchronized(&self, set: bool) -> MethodDeclaration { self.set_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Synchronized, set) }
	fn set_default(&self, set: bool) -> MethodDeclaration { self.set_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Default, set) }
	fn remove_body(&mut self) -> MethodDeclaration { self.set_body(null as BlockStmt) }
	fn resolve(&self) -> ResolvedMethodDeclaration { self.get_symbol_resolver().resolve_declaration(self, java::lang::class_of::<ResolvedMethodDeclaration>()) }
}

impl MethodDeclaration {
	pub fn new() -> MethodDeclaration {
		MethodDeclaration::new(null, NodeList::new(), NodeList::new(), NodeList::new(), ClassOrInterfaceType::new(), SimpleName::new(), NodeList::new(), NodeList::new(), BlockStmt::new(), null)
	}

	pub fn new(modifiers: &NodeList, r#type: &Type, name: &String) -> MethodDeclaration {
		MethodDeclaration::new(null, modifiers, NodeList::new(), NodeList::new(), r#type, SimpleName::new(name), NodeList::new(), NodeList::new(), BlockStmt::new(), null)
	}

	pub fn new(modifiers: &NodeList, name: &String, r#type: &Type, parameters: &NodeList) -> MethodDeclaration {
		MethodDeclaration::new(null, modifiers, NodeList::new(), NodeList::new(), r#type, SimpleName::new(name), parameters, NodeList::new(), BlockStmt::new(), null)
	}

	pub fn new(modifiers: &NodeList, annotations: &NodeList, type_parameters: &NodeList, r#type: &Type, name: &SimpleName, parameters: &NodeList, thrown_exceptions: &NodeList, body: &BlockStmt) -> MethodDeclaration {
		MethodDeclaration::new(null, modifiers, annotations, type_parameters, r#type, name, parameters, thrown_exceptions, body, null)
	}

	pub fn new(modifiers: &NodeList, annotations: &NodeList, type_parameters: &NodeList, r#type: &Type, name: &SimpleName, parameters: &NodeList, thrown_exceptions: &NodeList, body: &BlockStmt, receiver_parameter: &ReceiverParameter) -> MethodDeclaration {
		MethodDeclaration::new(null, modifiers, annotations, type_parameters, r#type, name, parameters, thrown_exceptions, body, receiver_parameter)
	}

	pub fn new(token_range: &TokenRange, modifiers: &NodeList, annotations: &NodeList, type_parameters: &NodeList, r#type: &Type, name: &SimpleName, parameters: &NodeList, thrown_exceptions: &NodeList, body: &BlockStmt, receiver_parameter: &ReceiverParameter) -> MethodDeclaration {
		let mut self_ = MethodDeclaration {
			base: CallableDeclaration::new(token_range, modifiers, annotations, type_parameters, name, parameters, thrown_exceptions, receiver_parameter),
			r#type: null,
			body: null,
		};

		self_.set_type(r#type);
		self_.set_body(body);
		self_.custom_initialization();
		self_
	}
}

impl NodeWithType for MethodDeclaration {}

impl NodeWithOptionalBlockStmt for MethodDeclaration {}

impl NodeWithJavadoc for MethodDeclaration {}

impl NodeWithDeclaration for MethodDeclaration {}

impl NodeWithSimpleName for MethodDeclaration {}

impl NodeWithParameters for MethodDeclaration {}

impl NodeWithThrownExceptions for MethodDeclaration {}

impl NodeWithTypeParameters for MethodDeclaration {}

impl NodeWithAccessModifiers for MethodDeclaration {}

impl NodeWithPublicModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithPrivateModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithProtectedModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithAbstractModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithStaticModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithFinalModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithStrictfpModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl Resolvable for MethodDeclaration {}

impl Cloneable for MethodDeclaration {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for MethodDeclaration {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for MethodDeclaration {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for MethodDeclaration {}

impl NodeWithRange for MethodDeclaration {}

impl NodeWithTokenRange for MethodDeclaration {}

impl NodeWithAnnotations for MethodDeclaration {}

impl NodeWithAccessModifiers for MethodDeclaration {}

impl NodeWithPublicModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithPrivateModifier for MethodDeclaration {}

impl NodeWithProtectedModifier for MethodDeclaration {}

impl NodeWithDeclaration for MethodDeclaration {}

impl NodeWithSimpleName for MethodDeclaration {}

impl NodeWithParameters for MethodDeclaration {}

impl NodeWithThrownExceptions for MethodDeclaration {}

impl NodeWithTypeParameters for MethodDeclaration {}

impl NodeWithJavadoc for MethodDeclaration {}

impl NodeWithAbstractModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithStaticModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithFinalModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}

impl NodeWithStrictfpModifier for MethodDeclaration {}

impl NodeWithModifiers for MethodDeclaration {}