use crate::com::github::javaparser::utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast::AllFieldsConstructor;
use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::StatementMetaModel;
use java::util::Optional;
use java::util::function::Consumer;

/// A base class for all statements.
/// @author Julio Vilmar Gesser
pub trait Statement: com::github::javaparser::ast::node::Node {
	fn is_assert_stmt(&self) -> bool;
	fn as_assert_stmt(&self) -> com::github::javaparser::ast::stmt::assert_stmt::AssertStmt;
	fn is_block_stmt(&self) -> bool;
	fn as_block_stmt(&self) -> com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
	fn is_break_stmt(&self) -> bool;
	fn as_break_stmt(&self) -> com::github::javaparser::ast::stmt::break_stmt::BreakStmt;
	fn is_continue_stmt(&self) -> bool;
	fn as_continue_stmt(&self) -> com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt;
	fn is_do_stmt(&self) -> bool;
	fn as_do_stmt(&self) -> com::github::javaparser::ast::stmt::do_stmt::DoStmt;
	fn is_empty_stmt(&self) -> bool;
	fn as_empty_stmt(&self) -> com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt;
	fn is_explicit_constructor_invocation_stmt(&self) -> bool;
	fn as_explicit_constructor_invocation_stmt(&self) -> com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
	fn is_expression_stmt(&self) -> bool;
	fn as_expression_stmt(&self) -> com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
	fn is_for_stmt(&self) -> bool;
	fn as_for_stmt(&self) -> com::github::javaparser::ast::stmt::for_stmt::ForStmt;
	fn is_if_stmt(&self) -> bool;
	fn as_if_stmt(&self) -> com::github::javaparser::ast::stmt::if_stmt::IfStmt;
	fn is_labeled_stmt(&self) -> bool;
	fn as_labeled_stmt(&self) -> com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt;
	fn is_local_class_declaration_stmt(&self) -> bool;
	fn is_local_record_declaration_stmt(&self) -> bool;
	fn as_local_class_declaration_stmt(&self) -> com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt;
	fn as_local_record_declaration_stmt(&self) -> com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt;
	fn is_return_stmt(&self) -> bool;
	fn as_return_stmt(&self) -> com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
	fn is_switch_stmt(&self) -> bool;
	fn as_switch_stmt(&self) -> com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt;
	fn is_synchronized_stmt(&self) -> bool;
	fn as_synchronized_stmt(&self) -> com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt;
	fn is_throw_stmt(&self) -> bool;
	fn as_throw_stmt(&self) -> com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt;
	fn is_try_stmt(&self) -> bool;
	fn as_try_stmt(&self) -> com::github::javaparser::ast::stmt::try_stmt::TryStmt;
	fn is_unparsable_stmt(&self) -> bool;
	fn as_unparsable_stmt(&self) -> com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt;
	fn is_while_stmt(&self) -> bool;
	fn as_while_stmt(&self) -> com::github::javaparser::ast::stmt::while_stmt::WhileStmt;
	fn if_assert_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_block_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_break_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_continue_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_do_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_empty_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_explicit_constructor_invocation_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_expression_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_for_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_if_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_labeled_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_local_class_declaration_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_local_record_declaration_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_return_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_switch_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_synchronized_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_throw_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_try_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_unparsable_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn if_while_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn to_assert_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_block_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_break_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_continue_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_do_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_empty_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_explicit_constructor_invocation_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_expression_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_for_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_if_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_labeled_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_local_class_declaration_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_local_record_declaration_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_return_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_switch_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_synchronized_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_throw_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_try_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_unparsable_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn to_while_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn is_for_each_stmt(&self) -> bool;
	fn as_for_each_stmt(&self) -> com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt;
	fn to_for_each_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn if_for_each_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
	fn is_yield_stmt(&self) -> bool;
	fn as_yield_stmt(&self) -> com::github::javaparser::ast::stmt::yield_stmt::YieldStmt;
	fn to_yield_stmt(&self) -> /* Java */ java::util::Optional /**/;
	fn if_yield_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/);
}

pub struct Statement {
	range: com::github::javaparser::range::Range,
	token_range: com::github::javaparser::token_range::TokenRange,
	parent_node: com::github::javaparser::ast::node::Node,
	child_nodes: /* Java */ java::util::ArrayList /**/,
	orphan_comments: /* Java */ java::util::ArrayList /**/,
	data: /* Java */ java::util::IdentityHashMap /**/ = null,
	comment: com::github::javaparser::ast::comments::comment::Comment,
	observers: /* Java */ java::util::ArrayList /**/,
	parsed: Parsedness = Parsedness::Parsed,
}

impl com::github::javaparser::ast::node::Node for Statement {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self) {}
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> com::github::javaparser::printer::printer::Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> com::github::javaparser::printer::printer::Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	fn create_default_printer(&self) -> com::github::javaparser::printer::printer::Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	fn create_default_printer(&self) -> com::github::javaparser::printer::printer::Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self) -> com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration { DefaultPrinterConfiguration::new() }
	/// This is a comment associated with this node.
	/// @return comment property
	fn get_comment(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.token_range) }
	fn set_token_range(&mut self, token_range: &com::github::javaparser::token_range::TokenRange) -> com::github::javaparser::ast::node::Node {
		self.tokenRange = token_range;
		if token_range == null || !(token_range.get_begin().has_range() && token_range.get_end().has_range()) {
			self.range = null;
		} else {
			self.range = Range::new(token_range.get_begin().get_range().get().begin, token_range.get_end().get_range().get().end);
		}
		return self;
	}
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: &com::github::javaparser::range::Range) -> com::github::javaparser::ast::node::Node {
		if self.range == range {
			return self;
		}
		self.notify_property_change(ObservableProperty::RANGE, self.range, range);
		self.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &com::github::javaparser::ast::comments::comment::Comment) -> com::github::javaparser::ast::node::Node {
		if self.comment == comment {
			return self;
		}
		self.notify_property_change(ObservableProperty::COMMENT, self.comment, comment);
		if self.comment != null {
			self.comment.set_commented_node(null)?;
		}
		self.comment = comment;
		if comment != null {
			self.comment.set_commented_node(self)?;
		}
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&self, comment: String) -> com::github::javaparser::ast::node::Node { self.set_comment(LineComment::new(comment))? }
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&self, comment: String) -> com::github::javaparser::ast::node::Node { self.set_comment(BlockComment::new(comment))? }
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> String {
		let printer: Printer = self.get_printer();
		if self.contains_data(self.LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = self.get_line_ending_style_or_default(LineSeparator::SYSTEM);
			if printer instanceof ConfigurablePrinter {
				let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
				let config: PrinterConfiguration = configurable_printer.get_configuration();
				if config != null {
					config.add_option(DefaultConfigurationOption::new(ConfigOption::END_OF_LINE_CHARACTER, &line_separator.as_raw_string()));
					configurable_printer.set_configuration(config);
				}
			}
		}
		return printer.print(self);
	}
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> String {
		let printer: Printer = self.get_printer();
		if self.contains_data(self.LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = self.get_line_ending_style_or_default(LineSeparator::SYSTEM);
			if printer instanceof ConfigurablePrinter {
				let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
				let config: PrinterConfiguration = configurable_printer.get_configuration();
				if config != null {
					config.add_option(DefaultConfigurationOption::new(ConfigOption::END_OF_LINE_CHARACTER, &line_separator.as_raw_string()));
					configurable_printer.set_configuration(config);
				}
			}
		}
		return printer.print(self);
	}
	fn hash_code(&self) -> i32 { HashCodeVisitor::hash_code(self) }
	fn equals(&self, obj: ()) -> bool {
		if !(obj instanceof Node) {
			return false;
		}
		return EqualsVisitor::equals(self, obj as Node);
	}
	fn get_parent_node(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> Vec<com::github::javaparser::ast::node::Node> { /* Java */ java::util::Collections /**/::unmodifiableList(self.child_nodes) }
	fn add_orphan_comment(&self, comment: &com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(ObservableProperty::COMMENT, null, comment);
		self.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &com::github::javaparser::ast::comments::comment::Comment) -> bool {
		let removed: bool = self.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(ObservableProperty::COMMENT, comment, null);
			comment.set_parent_node(null);
			self.orphan_comments.trimToSize();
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
	fn get_orphan_comments(&self) -> Vec<com::github::javaparser::ast::comments::comment::Comment> { /* Java */ java::util::Collections /**/::unmodifiableList(self.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> Vec<com::github::javaparser::ast::comments::comment::Comment> {
		let comments: Vec<Comment> = LinkedList::new(self.orphan_comments);
		for child in self.get_child_nodes() {
			child.get_comment().ifPresent(comments::add);
			comments.addAll(&child.get_all_contained_comments());
		}
		return comments;
	}
	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	fn set_parent_node(&mut self, new_parent_node: &com::github::javaparser::ast::node::Node) -> com::github::javaparser::ast::node::Node {
		if new_parent_node == self.parent_node {
			return self;
		}
		self.observers.forEach(|o| o.parent_change(self, self.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList<Node> = self.parent_node.childNodes;
			for i in 0..parent_child_nodes.size() {
				if parent_child_nodes.get(i) == self {
					parent_child_nodes.remove(i);
				}
			}
			parent_child_nodes.trimToSize();
		}
		self.parent_node = new_parent_node;
		// add to new parent, if any
		if self.parent_node != null {
			self.parent_node.childNodes.add(self);
		}
		return self;
	}
	fn set_as_parent_node_of(&self, child_node: &com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn try_add_import_to_parent_compilation_unit(&self, clazz: &/* Java */ java::lang::Class /**/) { .find_ancestor(CompilationUnit.class).if_present(|p| p.add_import(clazz)) }
	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_child_nodes_by_type<N>(&self, clazz: &/* Java */ java::lang::Class /**/) -> Vec<N> {
		let nodes: Vec<N> = ArrayList::new();
		for child in self.get_child_nodes() {
			if clazz.isInstance(child) {
				nodes.add(&clazz.cast(child));
			}
			nodes.addAll(&child.get_child_nodes_by_type(clazz));
		}
		return nodes;
	}
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_nodes_by_type<N>(&self, clazz: &/* Java */ java::lang::Class /**/) -> Vec<N> { self.get_child_nodes_by_type(clazz) }
	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	fn get_data<M>(&self, key: &com::github::javaparser::ast::data_key::DataKey) -> M {
		if self.data == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		let value: M = self.data.get(key) as M;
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
	fn find_data<M>(&self, key: &com::github::javaparser::ast::data_key::DataKey) -> /* Java */ java::util::Optional /**/ {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self) -> HashSet<com::github::javaparser::ast::data_key::DataKey> {
		if self.data == null {
			return /* Java */ java::util::Collections /**/::emptySet();
		}
		return self.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.data == null {
			self.data = IdentityHashMap::new();
		}
		self.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.data == null {
			return false;
		}
		return self.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &com::github::javaparser::ast::data_key::DataKey) {
		if self.data != null {
			self.data.remove(key);
		}
	}
	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn remove(&self) -> bool {
		if self.parent_node == null {
			return false;
		}
		return self.parent_node.remove(self);
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&self, node: &com::github::javaparser::ast::node::Node) -> bool {
		if self.parent_node == null {
			return false;
		}
		return self.parent_node.replace(self, node);
	}
	/// Forcibly removes this node from the AST.
	/// If it cannot be removed from the parent with remove(),
	/// it will try to remove its parent instead,
	/// until it finds a node that can be removed,
	/// or no parent can be found.
	/// <p>
	/// Since everything at CompilationUnit level is removable,
	/// this method will only (silently) fail when the node is in a detached AST fragment.
	fn remove_forced(&self) {
		if !self.remove() {
			self.get_parent_node().ifPresent(Node::remove);
		}
	}
	fn get_parent_node_for_children(&self) -> com::github::javaparser::ast::node::Node { self }
	fn set_as_parent_node_of(&self, child_node: &com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn notify_property_change<P>(&self, property: &ObservableProperty, old_value: P, new_value: P) { self.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.observers.remove(observer);
		self.observers.trimToSize();
	}
	fn register(&self, observer: &com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.observers.contains(observer) {
			self.observers.add(observer);
		}
	}
	fn register(&self, observer: &com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.observers.contains(observer) {
			self.observers.add(observer);
		}
	}
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: &com::github::javaparser::ast::observer::ast_observer::AstObserver) /* thrown(java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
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
	fn is_registered(&self, observer: &com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool { self.observers.contains(observer) }
	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn remove(&self) -> bool {
		if self.parent_node == null {
			return false;
		}
		return self.parent_node.remove(self);
	}
	fn remove_comment(&self) -> com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> com::github::javaparser::ast::stmt::statement::Statement { self.accept(CloneVisitor::new(), null) as Statement }
	fn get_meta_model(&self) -> com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel { JavaParserMetaModel::statementMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> Parsedness { self.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &Parsedness) -> com::github::javaparser::ast::node::Node {
		self.parsed = parsed;
		return self;
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&self, node: &com::github::javaparser::ast::node::Node) -> bool {
		if self.parent_node == null {
			return false;
		}
		return self.parent_node.replace(self, node);
	}
	/// Finds the root node of this AST by finding the topmost parent.
	fn find_root_node(&self) -> com::github::javaparser::ast::node::Node {
		let mut n: Node = self;
		while n.get_parent_node().isPresent() {
			n = n.get_parent_node().get();
		}
		return n;
	}
	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	fn find_compilation_unit(&self) -> /* Java */ java::util::Optional /**/ {
		let root_node: Node = self.find_root_node();
		if root_node instanceof CompilationUnit {
			return Optional::of(root_node as CompilationUnit);
		}
		return Optional::empty();
	}
	fn get_line_ending_style_or_default(&self, default_line_separator: &LineSeparator) -> LineSeparator {
		if self.get_line_ending_style().is_standard_eol() {
			return self.get_line_ending_style();
		}
		return default_line_separator;
	}
	fn get_line_ending_style(&self) -> LineSeparator {
		let mut current: Node = self;
		// First check this node
		if current.contains_data(Node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = current.get_data(Node::LINE_SEPARATOR_KEY)?;
			return line_separator;
		}
		// Then check parent/ancestor nodes
		while current.get_parent_node().isPresent() {
			current = current.get_parent_node().get();
			if current.contains_data(Node::LINE_SEPARATOR_KEY) {
				return current.get_data(Node::LINE_SEPARATOR_KEY)?;
			}
		}
		// Default to the system line separator if it's not already set within the parsed node/code.
		return LineSeparator::SYSTEM;
	}
	fn get_symbol_resolver(&self) -> com::github::javaparser::resolution::symbol_resolver::SymbolResolver { self.find_compilation_unit().map(|cu| {
		if cu.contains_data(self.SYMBOL_RESOLVER_KEY) {
			return cu.get_data(self.SYMBOL_RESOLVER_KEY)?;
		}
		return Err(IllegalStateException::new("Symbol resolution not configured: to configure consider setting a SymbolResolver in the ParserConfiguration"));
	}).orElseThrow(|| IllegalStateException::new("The node is not inserted in a CompilationUnit")) }
	fn tree_iterator(&self, traversal: &TreeTraversal) -> /* Java */ java::util::Iterator /**/ {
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
	fn tree_iterable(&self, traversal: &TreeTraversal) -> /* Java */ java::lang::Iterable /**/ { || self.tree_iterator(traversal)? }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &TreeTraversal) -> /* Java */ java::util::stream::Stream /**/ { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &TreeTraversal) -> /* Java */ java::util::stream::Stream /**/ { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &TreeTraversal, consumer: &/* Java */ java::util::function::Consumer /**/) {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal) {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &TreeTraversal, consumer: &/* Java */ java::util::function::Consumer /**/) {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal) {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &TreeTraversal, consumer: &/* Java */ java::util::function::Consumer /**/) {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal) {
			consumer.accept(node);
		}
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &/* Java */ java::lang::Class /**/) -> Vec<T> {
		/* final */ let found: Vec<T> = ArrayList::new();
		self.walk(node_type, found::add);
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &/* Java */ java::lang::Class /**/) -> Vec<T> {
		/* final */ let found: Vec<T> = ArrayList::new();
		self.walk(node_type, found::add);
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &/* Java */ java::lang::Class /**/) -> Vec<T> {
		/* final */ let found: Vec<T> = ArrayList::new();
		self.walk(node_type, found::add);
		return found;
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &TreeTraversal, consumer: &/* Java */ java::util::function::Function /**/) -> /* Java */ java::util::Optional /**/ {
		for node in self.tree_iterable(traversal) {
			/* final */ let result: Optional<T> = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &TreeTraversal, consumer: &/* Java */ java::util::function::Function /**/) -> /* Java */ java::util::Optional /**/ {
		for node in self.tree_iterable(traversal) {
			/* final */ let result: Optional<T> = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &TreeTraversal, consumer: &/* Java */ java::util::function::Function /**/) -> /* Java */ java::util::Optional /**/ {
		for node in self.tree_iterable(traversal) {
			/* final */ let result: Optional<T> = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/*
	     * Find a node by a range. The search is performed on the current node and its children.
	     */
	fn find_by_range(&self, range: &com::github::javaparser::range::Range) -> /* Java */ java::util::Optional /**/ {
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
			let found: Optional<Node> = child.find_by_range(range);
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
	fn is_ancestor_of(&self, descendant: &com::github::javaparser::ast::node::Node) -> bool { self != descendant && self.find_first(Node.class, |n| n == descendant).isPresent() }
	/*
	     * Returns true if the node has an (optional) scope expression eg. method calls (object.method())
	     */
	fn has_scope(&self) -> bool { (NodeWithOptionalScope.class.isAssignableFrom(&self.getClass()) && (self as NodeWithOptionalScope).get_scope().isPresent()) || (NodeWithScope.class.isAssignableFrom(&self.getClass()) && (self as NodeWithScope).get_scope() != null) }
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self) -> bool { self.is_phantom(self) }
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self) -> bool { self.is_phantom(self) }
	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(&self, node: &com::github::javaparser::ast::node::Node, levels: i32) -> bool { node.get_parent_node().isPresent() && (self.is_phantom(&node.get_parent_node().get())? || self.in_phantom_node(&node.get_parent_node().get(), levels - 1)?) }
}

impl com::github::javaparser::ast::stmt::statement::Statement for Statement {
	fn is_assert_stmt(&self) -> bool { false }
	fn as_assert_stmt(&self) -> com::github::javaparser::ast::stmt::assert_stmt::AssertStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AssertStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_block_stmt(&self) -> bool { false }
	fn as_block_stmt(&self) -> com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BlockStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_break_stmt(&self) -> bool { false }
	fn as_break_stmt(&self) -> com::github::javaparser::ast::stmt::break_stmt::BreakStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BreakStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_continue_stmt(&self) -> bool { false }
	fn as_continue_stmt(&self) -> com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ContinueStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_do_stmt(&self) -> bool { false }
	fn as_do_stmt(&self) -> com::github::javaparser::ast::stmt::do_stmt::DoStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not DoStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_empty_stmt(&self) -> bool { false }
	fn as_empty_stmt(&self) -> com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EmptyStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_explicit_constructor_invocation_stmt(&self) -> bool { false }
	fn as_explicit_constructor_invocation_stmt(&self) -> com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ExplicitConstructorInvocationStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_expression_stmt(&self) -> bool { false }
	fn as_expression_stmt(&self) -> com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ExpressionStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_for_stmt(&self) -> bool { false }
	fn as_for_stmt(&self) -> com::github::javaparser::ast::stmt::for_stmt::ForStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ForStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_if_stmt(&self) -> bool { false }
	fn as_if_stmt(&self) -> com::github::javaparser::ast::stmt::if_stmt::IfStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not IfStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_labeled_stmt(&self) -> bool { false }
	fn as_labeled_stmt(&self) -> com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LabeledStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_local_class_declaration_stmt(&self) -> bool { false }
	fn is_local_record_declaration_stmt(&self) -> bool { false }
	fn as_local_class_declaration_stmt(&self) -> com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LocalClassDeclarationStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn as_local_record_declaration_stmt(&self) -> com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LocalRecordDeclarationStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_return_stmt(&self) -> bool { false }
	fn as_return_stmt(&self) -> com::github::javaparser::ast::stmt::return_stmt::ReturnStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ReturnStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_switch_stmt(&self) -> bool { false }
	fn as_switch_stmt(&self) -> com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SwitchStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_synchronized_stmt(&self) -> bool { false }
	fn as_synchronized_stmt(&self) -> com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SynchronizedStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_throw_stmt(&self) -> bool { false }
	fn as_throw_stmt(&self) -> com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ThrowStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_try_stmt(&self) -> bool { false }
	fn as_try_stmt(&self) -> com::github::javaparser::ast::stmt::try_stmt::TryStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TryStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_unparsable_stmt(&self) -> bool { false }
	fn as_unparsable_stmt(&self) -> com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not UnparsableStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_while_stmt(&self) -> bool { false }
	fn as_while_stmt(&self) -> com::github::javaparser::ast::stmt::while_stmt::WhileStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not WhileStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_assert_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_block_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_break_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_continue_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_do_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_empty_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_explicit_constructor_invocation_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_expression_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_for_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_if_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_labeled_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_local_class_declaration_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_local_record_declaration_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_return_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_switch_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_synchronized_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_throw_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_try_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_unparsable_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_while_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn to_assert_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_block_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_break_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_continue_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_do_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_empty_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_explicit_constructor_invocation_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_expression_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_for_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_if_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_labeled_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_local_class_declaration_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_local_record_declaration_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_return_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_switch_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_synchronized_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_throw_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_try_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_unparsable_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_while_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn is_for_each_stmt(&self) -> bool { false }
	fn as_for_each_stmt(&self) -> com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ForEachStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_for_each_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_for_each_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn is_yield_stmt(&self) -> bool { false }
	fn as_yield_stmt(&self) -> com::github::javaparser::ast::stmt::yield_stmt::YieldStmt {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not YieldStmt, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_yield_stmt(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_yield_stmt(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
}

impl Statement {
	pub fn new() -> com::github::javaparser::ast::stmt::statement::Statement {
		this(null);
	}

	pub fn new(token_range: &com::github::javaparser::token_range::TokenRange) -> com::github::javaparser::ast::stmt::statement::Statement {
		super(token_range);
		self.custom_initialization();
	}
}

impl /* Java */ java::lang::Cloneable /**/ for Statement {}

impl com::github::javaparser::has_parent_node::HasParentNode for Statement {}

impl com::github::javaparser::ast::observer::observable::Observable for Statement {}

impl com::github::javaparser::ast::visitor::visitable::Visitable for Statement {}

impl com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for Statement {}

impl com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for Statement {}