use crate::com::github::javaparser::ast::stmt::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::all_fields_constructor::AllFieldsConstructor;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::metamodel::try_stmt_meta_model::TryStmtMetaModel;
use java::util::Optional;
use java::util::function::Consumer;

/// <h1>The try statement</h1>
/// <h2>Java 1.0-6</h2>
/// <pre>
/// try {
/// // ...
/// } catch (IOException e) {
/// // ...
/// } finally {
/// // ...
/// }
/// </pre>
/// In this code, "// do things" is the content of the tryBlock, there is one catch clause that catches IOException e,
/// and there is a finally block.
/// <p>
/// The catch and finally blocks are optional, but they should not be empty at the same time.
/// <h2>Java 7-8</h2>
/// <pre>
/// try (InputStream i = new FileInputStream("file")) {
/// // ...
/// } catch (IOException|NullPointerException e) {
/// // ...
/// } finally {
/// // ...
/// }
/// </pre>
/// Java 7 introduced two things:
/// <ul>
/// <li>Resources can be specified after "try", but only variable declarations (VariableDeclarationExpr.)</li>
/// <li>A single catch can catch multiple exception types. This uses the IntersectionType.</li>
/// </ul>
/// <h2>Java 9+</h2>
/// <pre>
/// try (r) {
/// // ...
/// } catch (IOException|NullPointerException e) {
/// // ...
/// } finally {
/// // ...
/// }
/// </pre>
/// Java 9 finishes resources: you can now refer to a resource that was declared somewhere else.
/// The following types are allowed:
/// <ul>
/// <li>VariableDeclarationExpr: "X x = new X()" like in Java 7-8.</li>
/// <li>NameExpr: "a".</li>
/// <li>FieldAccessExpr: "x.y.z", "super.test" etc.</li>
/// </ul>
/// @author Julio Vilmar Gesser
/// @see CatchClause
/// @see com.github.javaparser.ast.type.IntersectionType
/// @see com.github.javaparser.ast.expr.FieldAccessExpr
/// @see com.github.javaparser.ast.expr.NameExpr
pub trait TryStmt: Statement {
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &VoidVisitor, arg: A);
	fn get_catch_clauses(&self) -> NodeList;
	fn get_finally_block(&self) -> Optional;
	fn get_try_block(&self) -> BlockStmt;
	fn get_resources(&self) -> NodeList;
	fn set_catch_clauses(&mut self, catch_clauses: &NodeList) -> TryStmt;
	fn set_finally_block(&mut self, finally_block: &BlockStmt) -> TryStmt;
	fn set_try_block(&mut self, try_block: &BlockStmt) -> TryStmt;
	fn set_resources(&mut self, resources: &NodeList) -> TryStmt;
	fn remove_finally_block(&mut self) -> TryStmt;
}

pub struct TryStmt {
	base: Statement,
	resources: NodeList,
	try_block: BlockStmt,
	catch_clauses: NodeList,
	finally_block: BlockStmt,
}

impl Node for TryStmt {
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
	fn get_comment(&self) -> Optional { Optional::ofNullable(self.base.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> Optional { Optional::ofNullable(self.base.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> Optional { Optional::ofNullable(self.base.base.token_range) }
	fn set_token_range(&mut self, token_range: &TokenRange) -> Node {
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
	fn set_range(&mut self, range: &Range) -> Node {
		if self.base.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.base.range, range);
		self.base.base.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &Comment) -> Node {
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
	fn get_parent_node(&self) -> Optional { Optional::ofNullable(self.base.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> List { Collections::unmodifiableList(self.base.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &Comment) -> bool {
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
	fn get_orphan_comments(&self) -> List { Collections::unmodifiableList(self.base.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> List {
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
	fn set_parent_node(&mut self, new_parent_node: &Node) -> Node {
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
	fn find_data<M>(&self, key: &DataKey) -> Optional {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self) -> Set {
		if self.base.base.data == null {
			return Collections::emptySet();
		}
		return self.base.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &DataKey, object: M) {
		if self.base.base.data == null {
			self.base.base.data = IdentityHashMap::new();
		}
		self.base.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &DataKey) -> bool {
		if self.base.base.data == null {
			return false;
		}
		return self.base.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &DataKey) {
		if self.base.base.data != null {
			self.base.base.data.remove(key);
		}
	}
	fn remove(&mut self, node: &Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.catch_clauses.size() {
			if self.catch_clauses.get(i) == node {
				self.catch_clauses.remove(i);
				return true;
			}
		}
		if self.finally_block != null {
			if node == self.finally_block {
				self.remove_finally_block();
				return true;
			}
		}
		for i in 0..self.resources.size() {
			if self.resources.get(i) == node {
				self.resources.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &Node, replacement_node: &Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.catch_clauses.size() {
			if self.catch_clauses.get(i) == node {
				self.catch_clauses.set(i, replacement_node as CatchClause)?;
				return true;
			}
		}
		if self.finally_block != null {
			if node == self.finally_block {
				self.set_finally_block(replacement_node as BlockStmt);
				return true;
			}
		}
		for i in 0..self.resources.size() {
			if self.resources.get(i) == node {
				self.resources.set(i, replacement_node as Expression)?;
				return true;
			}
		}
		if node == self.try_block {
			self.set_try_block(replacement_node as BlockStmt)?;
			return true;
		}
		return self.base.replace(node, replacement_node)?;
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
	fn notify_property_change<P>(&self, property: &ObservableProperty, old_value: P, new_value: P) { self.base.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &AstObserver) {
		self.base.base.observers.remove(observer);
		self.base.base.observers.trimToSize();
	}
	fn register(&self, observer: &AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.observers.contains(observer) {
			self.base.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.observers.contains(observer) {
			self.base.base.observers.add(observer);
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
	fn is_registered(&self, observer: &AstObserver) -> bool { self.base.base.observers.contains(observer) }
	fn remove(&mut self, node: &Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.catch_clauses.size() {
			if self.catch_clauses.get(i) == node {
				self.catch_clauses.remove(i);
				return true;
			}
		}
		if self.finally_block != null {
			if node == self.finally_block {
				self.remove_finally_block();
				return true;
			}
		}
		for i in 0..self.resources.size() {
			if self.resources.get(i) == node {
				self.resources.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> TryStmt { self.accept(CloneVisitor::new(), null) as TryStmt }
	fn get_meta_model(&self) -> TryStmtMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::tryStmtMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> Parsedness { self.base.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &Parsedness) -> Node {
		self.base.base.parsed = parsed;
		return self;
	}
	fn replace(&mut self, node: &Node, replacement_node: &Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.catch_clauses.size() {
			if self.catch_clauses.get(i) == node {
				self.catch_clauses.set(i, replacement_node as CatchClause)?;
				return true;
			}
		}
		if self.finally_block != null {
			if node == self.finally_block {
				self.set_finally_block(replacement_node as BlockStmt);
				return true;
			}
		}
		for i in 0..self.resources.size() {
			if self.resources.get(i) == node {
				self.resources.set(i, replacement_node as Expression)?;
				return true;
			}
		}
		if node == self.try_block {
			self.set_try_block(replacement_node as BlockStmt)?;
			return true;
		}
		return self.base.replace(node, replacement_node)?;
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

impl Statement for TryStmt {
	fn is_assert_stmt(&self) -> bool { false }
	fn as_assert_stmt(&self) -> AssertStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AssertStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_block_stmt(&self) -> bool { false }
	fn as_block_stmt(&self) -> BlockStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BlockStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_break_stmt(&self) -> bool { false }
	fn as_break_stmt(&self) -> BreakStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BreakStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_continue_stmt(&self) -> bool { false }
	fn as_continue_stmt(&self) -> ContinueStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ContinueStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_do_stmt(&self) -> bool { false }
	fn as_do_stmt(&self) -> DoStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not DoStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_empty_stmt(&self) -> bool { false }
	fn as_empty_stmt(&self) -> EmptyStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EmptyStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_explicit_constructor_invocation_stmt(&self) -> bool { false }
	fn as_explicit_constructor_invocation_stmt(&self) -> ExplicitConstructorInvocationStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ExplicitConstructorInvocationStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_expression_stmt(&self) -> bool { false }
	fn as_expression_stmt(&self) -> ExpressionStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ExpressionStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_for_stmt(&self) -> bool { false }
	fn as_for_stmt(&self) -> ForStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ForStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_if_stmt(&self) -> bool { false }
	fn as_if_stmt(&self) -> IfStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not IfStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_labeled_stmt(&self) -> bool { false }
	fn as_labeled_stmt(&self) -> LabeledStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LabeledStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_local_class_declaration_stmt(&self) -> bool { false }
	fn is_local_record_declaration_stmt(&self) -> bool { false }
	fn as_local_class_declaration_stmt(&self) -> LocalClassDeclarationStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LocalClassDeclarationStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn as_local_record_declaration_stmt(&self) -> LocalRecordDeclarationStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LocalRecordDeclarationStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_return_stmt(&self) -> bool { false }
	fn as_return_stmt(&self) -> ReturnStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ReturnStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_switch_stmt(&self) -> bool { false }
	fn as_switch_stmt(&self) -> SwitchStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SwitchStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_synchronized_stmt(&self) -> bool { false }
	fn as_synchronized_stmt(&self) -> SynchronizedStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SynchronizedStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_throw_stmt(&self) -> bool { false }
	fn as_throw_stmt(&self) -> ThrowStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ThrowStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_try_stmt(&self) -> bool { true }
	fn as_try_stmt(&self) -> TryStmt { self }
	fn is_unparsable_stmt(&self) -> bool { false }
	fn as_unparsable_stmt(&self) -> UnparsableStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not UnparsableStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_while_stmt(&self) -> bool { false }
	fn as_while_stmt(&self) -> WhileStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not WhileStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_assert_stmt(&self, action: &Consumer) {}
	fn if_block_stmt(&self, action: &Consumer) {}
	fn if_break_stmt(&self, action: &Consumer) {}
	fn if_continue_stmt(&self, action: &Consumer) {}
	fn if_do_stmt(&self, action: &Consumer) {}
	fn if_empty_stmt(&self, action: &Consumer) {}
	fn if_explicit_constructor_invocation_stmt(&self, action: &Consumer) {}
	fn if_expression_stmt(&self, action: &Consumer) {}
	fn if_for_stmt(&self, action: &Consumer) {}
	fn if_if_stmt(&self, action: &Consumer) {}
	fn if_labeled_stmt(&self, action: &Consumer) {}
	fn if_local_class_declaration_stmt(&self, action: &Consumer) {}
	fn if_local_record_declaration_stmt(&self, action: &Consumer) {}
	fn if_return_stmt(&self, action: &Consumer) {}
	fn if_switch_stmt(&self, action: &Consumer) {}
	fn if_synchronized_stmt(&self, action: &Consumer) {}
	fn if_throw_stmt(&self, action: &Consumer) {}
	fn if_try_stmt(&self, action: &Consumer) { action.accept(self) }
	fn if_unparsable_stmt(&self, action: &Consumer) {}
	fn if_while_stmt(&self, action: &Consumer) {}
	fn to_assert_stmt(&self) -> Optional { Optional::empty() }
	fn to_block_stmt(&self) -> Optional { Optional::empty() }
	fn to_break_stmt(&self) -> Optional { Optional::empty() }
	fn to_continue_stmt(&self) -> Optional { Optional::empty() }
	fn to_do_stmt(&self) -> Optional { Optional::empty() }
	fn to_empty_stmt(&self) -> Optional { Optional::empty() }
	fn to_explicit_constructor_invocation_stmt(&self) -> Optional { Optional::empty() }
	fn to_expression_stmt(&self) -> Optional { Optional::empty() }
	fn to_for_stmt(&self) -> Optional { Optional::empty() }
	fn to_if_stmt(&self) -> Optional { Optional::empty() }
	fn to_labeled_stmt(&self) -> Optional { Optional::empty() }
	fn to_local_class_declaration_stmt(&self) -> Optional { Optional::empty() }
	fn to_local_record_declaration_stmt(&self) -> Optional { Optional::empty() }
	fn to_return_stmt(&self) -> Optional { Optional::empty() }
	fn to_switch_stmt(&self) -> Optional { Optional::empty() }
	fn to_synchronized_stmt(&self) -> Optional { Optional::empty() }
	fn to_throw_stmt(&self) -> Optional { Optional::empty() }
	fn to_try_stmt(&self) -> Optional { Optional::of(self) }
	fn to_unparsable_stmt(&self) -> Optional { Optional::empty() }
	fn to_while_stmt(&self) -> Optional { Optional::empty() }
	fn is_for_each_stmt(&self) -> bool { false }
	fn as_for_each_stmt(&self) -> ForEachStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ForEachStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_for_each_stmt(&self) -> Optional { Optional::empty() }
	fn if_for_each_stmt(&self, action: &Consumer) {}
	fn is_yield_stmt(&self) -> bool { false }
	fn as_yield_stmt(&self) -> YieldStmt {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not YieldStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_yield_stmt(&self) -> Optional { Optional::empty() }
	fn if_yield_stmt(&self, action: &Consumer) {}
}

impl TryStmt for TryStmt {
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_catch_clauses(&self) -> NodeList { self.catch_clauses }
	fn get_finally_block(&self) -> Optional { Optional::ofNullable(self.finally_block) }
	fn get_try_block(&self) -> BlockStmt { self.try_block }
	fn get_resources(&self) -> NodeList { self.resources }
	fn set_catch_clauses(&mut self, catch_clauses: &NodeList) -> TryStmt {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(catch_clauses)?;
		if catch_clauses == self.catchClauses {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::CatchClauses, self.catchClauses, catch_clauses);
		if self.catchClauses != null {
			self.catchClauses.set_parent_node(null);
		}
		self.catchClauses = catch_clauses;
		self.set_as_parent_node_of(catch_clauses);
		return self;
	}
	fn set_finally_block(&mut self, finally_block: &BlockStmt) -> TryStmt {
		if finally_block == self.finallyBlock {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::FinallyBlock, self.finallyBlock, finally_block);
		if self.finallyBlock != null {
			self.finallyBlock.set_parent_node(null);
		}
		self.finallyBlock = finally_block;
		self.set_as_parent_node_of(finally_block);
		return self;
	}
	fn set_try_block(&mut self, try_block: &BlockStmt) -> TryStmt {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(try_block)?;
		if try_block == self.tryBlock {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::TryBlock, self.tryBlock, try_block);
		if self.tryBlock != null {
			self.tryBlock.set_parent_node(null);
		}
		self.tryBlock = try_block;
		self.set_as_parent_node_of(try_block);
		return self;
	}
	fn set_resources(&mut self, resources: &NodeList) -> TryStmt {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(resources)?;
		if resources == self.resources {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Resources, self.resources, resources);
		if self.resources != null {
			self.resources.set_parent_node(null);
		}
		self.resources = resources;
		self.set_as_parent_node_of(resources);
		return self;
	}
	fn remove_finally_block(&mut self) -> TryStmt { self.set_finally_block(null as BlockStmt) }
}

impl TryStmt {
	pub fn new() -> TryStmt {
		TryStmt::new(null, NodeList::new(), BlockStmt::new(), NodeList::new(), null)
	}

	pub fn new(try_block: &BlockStmt, catch_clauses: &NodeList, finally_block: &BlockStmt) -> TryStmt {
		TryStmt::new(null, NodeList::new(), try_block, catch_clauses, finally_block)
	}

	pub fn new(resources: &NodeList, try_block: &BlockStmt, catch_clauses: &NodeList, finally_block: &BlockStmt) -> TryStmt {
		TryStmt::new(null, resources, try_block, catch_clauses, finally_block)
	}

	pub fn new(token_range: &TokenRange, resources: &NodeList, try_block: &BlockStmt, catch_clauses: &NodeList, finally_block: &BlockStmt) -> TryStmt {
		let mut self_ = TryStmt {
			base: Statement::new(token_range),
			resources: null,
			try_block: null,
			catch_clauses: null,
			finally_block: null,
		};

		self_.set_resources(resources);
		self_.set_try_block(try_block);
		self_.set_catch_clauses(catch_clauses);
		self_.set_finally_block(finally_block);
		self_.custom_initialization();
		self_
	}
}

impl Cloneable for TryStmt {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for TryStmt {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for TryStmt {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for TryStmt {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for TryStmt {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for TryStmt {}