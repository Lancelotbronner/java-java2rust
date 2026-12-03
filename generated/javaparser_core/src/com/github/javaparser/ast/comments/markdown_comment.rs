use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::all_fields_constructor::AllFieldsConstructor;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::markdown_comment_meta_model::MarkdownCommentMetaModel;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::Optional;
use java::util::function::Consumer;
use java::util::regex::Matcher;
use java::util::regex::Pattern;

/// https://openjdk.org/jeps/467 added support for markdown JavaDoc comments
/// /// That are prefixed with ///
/// /// Support `markdown` markup and references
/// /// And supports substrings not allowed in regular block comments, e.g. *_no_space_here_/
/// <p>
/// While these comments could be seen as a series of single line comments, they are functionally block comments.
/// The {@code MarkdownComment} class adds support for this, although special handling is required for the content
/// of these comments, since the header is no longer only applied to the start of the comment, but rather to the
/// start of each line.
pub trait MarkdownComment: crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment {
	/// Returns the Markdown content of this comment as defined in <a href="https://openjdk.org/jeps/467">JEP 467</a>:
	/// <blockquote cite="https://openjdk.org/jeps/467">
	/// Because horizontal whitespace at the beginning and end of each line of Markdown text may be significant,
	/// the content of a Markdown documentation comment is determined as follows:
	/// -- Any leading whitespace and the three initial / characters are removed from each line.
	/// -- The lines are shifted left, by removing leading whitespace characters, until the non-blank line with the
	/// least leading whitespace has no remaining leading whitespace.
	/// -- Additional leading whitespace and any trailing whitespace in each line is preserved, because it may be
	/// significant. For example, whitespace at the beginning of a line may indicate an indented code block or the
	/// continuation of a list item, and whitespace at the end of a line may indicate a hard line break.
	/// </blockquote>
	fn get_markdown_content(&self) -> java::lang::String;
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
}

pub struct MarkdownComment {
	base: crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment,
}

impl crate::com::github::javaparser::ast::node::Node for MarkdownComment {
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
	fn get_comment(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.token_range) }
	fn set_token_range(&mut self, token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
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
	fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.base.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.base.base.range, range);
		self.base.base.base.range = range;
		return self;
	}
	fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		// comments on comments are not allowed, so we override setComment(Comment) here
		if comment != null {
			return Err(IllegalArgumentException::new("A comment cannot be commented."));
		}
		return self.base.set_comment(comment)?;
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
	fn get_parent_node(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.base.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.base.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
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
	fn get_orphan_comments(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.base.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> java::util::List {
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
	fn set_parent_node(&mut self, new_parent_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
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
	fn find_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> java::util::Optional {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self) -> java::util::Set {
		if self.base.base.base.data == null {
			return java::util::Collections::emptySet();
		}
		return self.base.base.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &crate::com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.base.base.base.data == null {
			self.base.base.base.data = IdentityHashMap::new();
		}
		self.base.base.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.base.base.base.data == null {
			return false;
		}
		return self.base.base.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) {
		if self.base.base.base.data != null {
			self.base.base.base.data.remove(key);
		}
	}
	fn remove(&mut self) -> bool {
		if self.base.base.commentedNode != null {
			self.base.base.commentedNode.set_comment(null)?;
			return true;
		}
		if self.get_parent_node().isPresent() {
			return self.get_parent_node().get().remove_orphan_comment(self);
		}
		return false;
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if self.base.base.base.parent_node == null {
			return false;
		}
		return self.base.base.base.parent_node.replace(self, node)?;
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
	fn notify_property_change<P>(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: P, new_value: P) { self.base.base.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.base.base.base.observers.remove(observer);
		self.base.base.base.observers.trimToSize();
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.base.observers.contains(observer) {
			self.base.base.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.base.observers.contains(observer) {
			self.base.base.base.observers.add(observer);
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
	fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool { self.base.base.base.observers.contains(observer) }
	fn remove(&mut self) -> bool {
		if self.base.base.commentedNode != null {
			self.base.base.commentedNode.set_comment(null)?;
			return true;
		}
		if self.get_parent_node().isPresent() {
			return self.get_parent_node().get().remove_orphan_comment(self);
		}
		return false;
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment { self.accept(CloneVisitor::new(), null) as MarkdownComment }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::markdown_comment_meta_model::MarkdownCommentMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::markdownCommentMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness { self.base.base.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.base.base.base.parsed = parsed;
		return self;
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if self.base.base.base.parent_node == null {
			return false;
		}
		return self.base.base.base.parent_node.replace(self, node)?;
	}
	fn find_root_node(&self) -> crate::com::github::javaparser::ast::node::Node {
		// (Non-orphan) comments are not integrated into the normal AST; we need to get the commented node first.
		let mut n: Node = self.get_commented_node().orElse(self);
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

impl crate::com::github::javaparser::ast::comments::comment::Comment for MarkdownComment {
	/// Return the text of the comment.
	/// @return text of the comment
	fn get_content(&self) -> java::lang::String { self.base.base.content }
	/// Sets the text of the comment.
	/// @param content the text of the comment to set
	fn set_content(&mut self, content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(content)?;
		if content.equals(self.base.base.content) {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Content, self.base.base.content, content);
		self.base.base.content = content;
		return self;
	}
	fn is_line_comment(&self) -> bool { false }
	fn as_line_comment(&self) -> crate::com::github::javaparser::ast::comments::line_comment::LineComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LineComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn get_commented_node(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.commentedNode) }
	/// Sets the commentedNode
	/// @param commentedNode the commentedNode, can be null
	/// @return this, the Comment
	fn set_commented_node(&mut self, commented_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::CommentedNode, self.base.base.commentedNode, commented_node);
		if commented_node == null {
			self.base.base.commentedNode = null;
			return self;
		}
		if commented_node == self {
			return Err(IllegalArgumentException::new());
		}
		if java::lang::instance_of::<Comment>(commented_node) {
			return Err(IllegalArgumentException::new());
		}
		self.base.base.commentedNode = commented_node;
		return self;
	}
	fn is_orphan(&self) -> bool { self.base.base.commentedNode == null }
	fn is_block_comment(&self) -> bool { false }
	fn as_block_comment(&self) -> crate::com::github::javaparser::ast::comments::block_comment::BlockComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BlockComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_javadoc_comment(&self) -> bool { true }
	fn as_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment { self }
	fn if_block_comment(&self, action: &java::util::function::Consumer) {}
	fn if_javadoc_comment(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_line_comment(&self, action: &java::util::function::Consumer) {}
	fn to_block_comment(&self) -> java::util::Optional { Optional::empty() }
	fn to_javadoc_comment(&self) -> java::util::Optional { Optional::of(self) }
	fn to_line_comment(&self) -> java::util::Optional { Optional::empty() }
	/// For other comment types, the header is the character sequence that starts the comment, i.e. /* for block
	/// comments and // for line comments and the footer is the character sequence that ends the comment, i.e. * / for
	/// block comments, but empty for line comments. These comments can then be reconstructed with
	/// c.getHeader() + c.getContent() + c.getFooter().
	/// For Markdown comments, this model doesn't fit as well, since the header is now a character sequence that
	/// appears at the start of each line. For ease of use, the leading /// is now included in the comment content,
	/// returned by the getContent() method, while the getMarkdownContent() method returns the comment content with the
	/// leading /// stripped from each line.
	/// @return the empty string
	fn get_header(&self) -> java::lang::String { "" }
	/// Markdown comments are not terminated by a specific character sequence, so just use the empty string as a footer.
	/// @return the empty string
	fn get_footer(&self) -> java::lang::String { "" }
	fn as_string(&self) -> java::lang::String {
		let content: String = self.get_content();
		// Try to preserve line separators
		let line_separator: String = self.get_line_ending_style().as_raw_string();
		let lines: [String; _] = content.split(line_separator);
		let builder: StringBuilder = StringBuilder::new();
		for line in lines {
			builder.append(&self.get_header());
			builder.append(line);
			builder.append(line_separator);
		}
		return builder.toString();
	}
	fn is_markdown_comment(&self) -> bool { true }
	fn as_markdown_comment(&self) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment { self }
	fn to_markdown_comment(&self) -> java::util::Optional { Optional::of(self) }
	fn if_markdown_comment(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn is_traditional_javadoc_comment(&self) -> bool { false }
	fn as_traditional_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TraditionalJavadocComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_traditional_javadoc_comment(&self) -> java::util::Optional { Optional::empty() }
	fn if_traditional_javadoc_comment(&self, action: &java::util::function::Consumer) {}
}

impl crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment for MarkdownComment {
	fn parse(&self) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc { crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_javadoc(&self.get_content(), &self.is_markdown_comment())? }
}

impl crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment for MarkdownComment {
	/// Returns the Markdown content of this comment as defined in <a href="https://openjdk.org/jeps/467">JEP 467</a>:
	/// <blockquote cite="https://openjdk.org/jeps/467">
	/// Because horizontal whitespace at the beginning and end of each line of Markdown text may be significant,
	/// the content of a Markdown documentation comment is determined as follows:
	/// -- Any leading whitespace and the three initial / characters are removed from each line.
	/// -- The lines are shifted left, by removing leading whitespace characters, until the non-blank line with the
	/// least leading whitespace has no remaining leading whitespace.
	/// -- Additional leading whitespace and any trailing whitespace in each line is preserved, because it may be
	/// significant. For example, whitespace at the beginning of a line may indicate an indented code block or the
	/// continuation of a list item, and whitespace at the end of a line may indicate a hard line break.
	/// </blockquote>
	fn get_markdown_content(&self) -> java::lang::String {
		let content: String = self.get_content();
		// Start by isolating the lines to make calculating and stripping leading whitespace easier
		let comment_lines: ArrayList = ArrayList::new();
		comment_lines.addAll(&Arrays::asList(&content.split("(\r\n|\r|\n)")));
		let formatted_lines: ArrayList = ArrayList::new();
		for line in comment_lines {
			// Use pattern matching to strip leading whitespace followed by /// for each of the lines.
			let matcher: Matcher = crate::com::github::javaparser::ast::comments::markdown_comment::markdownLinePattern.matcher(line);
			if matcher.matches() {
				formatted_lines.add(&matcher.group(1));
			} else {
				formatted_lines.add(line);
			}
		}
		// Find the length of the shortest whitespace prefix for all the lines so that this can be stripped according
		// to the Java specification. For example, treating . as whitespace in the example below, 2 spaces will be
		// stripped:
		// ///....prefix_length=4
		// ///......prefix_length=8
		// ///..prefix_length=2
		let mut shortest_whitespace_prefix: i32 = Integer::MAX_VALUE;
		for line in formatted_lines {
			for i in 0..line.length() {
				if !Character::isWhitespace(&line.charAt(i)) {
					shortest_whitespace_prefix = Math::min(shortest_whitespace_prefix, i);
					break;
				}
			}
		}
		let content_builder: StringBuilder = StringBuilder::new();
		let line_separator: LineSeparator = LineSeparator::detect(content);
		// pattern match above.
		for i in 0..formatted_lines.size() {
			let line: String = formatted_lines.get(i);
			if line.trim().isEmpty() {
				content_builder.append(line);
			} else {
				content_builder.append(&line.substring(shortest_whitespace_prefix));
			}
			if i != formatted_lines.size() - 1 {
				content_builder.append(&line_separator.as_raw_string());
			}
		}
		return content_builder.toString();
	}
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
}

impl MarkdownComment {
	pub fn new() -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		let mut self_ = MarkdownComment::new(null, "empty");
		self_
	}

	pub fn new(content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		let mut self_ = MarkdownComment::new(null, content);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		let mut self_ = MarkdownComment {
			base: JavadocComment::new(token_range, content),
		};

		self_.custom_initialization();
		self_
	}
}

impl java::lang::Cloneable for MarkdownComment {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for MarkdownComment {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for MarkdownComment {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for MarkdownComment {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for MarkdownComment {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for MarkdownComment {}

static markdownLinePattern: java::util::regex::Pattern = Pattern::compile("^\\s*///(.*)$");