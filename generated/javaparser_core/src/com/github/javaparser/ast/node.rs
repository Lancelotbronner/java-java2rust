use crate::com::github::javaparser::ast::node::Parsedness::PARSED;
use crate::com::github::javaparser::ast::node::TreeTraversal::PREORDER;
use java::util::Collections::emptySet;
use java::util::Collections::unmodifiableList;
use java::util::Spliterator::DISTINCT;
use java::util::Spliterator::NONNULL;
use crate::com::github::javaparser::has_parent_node::HasParentNode;
use crate::com::github::javaparser::position::Position;
use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use crate::com::github::javaparser::ast::node_types::node_with_optional_scope::NodeWithOptionalScope;
use crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange;
use crate::com::github::javaparser::ast::node_types::node_with_scope::NodeWithScope;
use crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange;
use crate::com::github::javaparser::ast::observer::ast_observer::AstObserver;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::observer::propagating_ast_observer::PropagatingAstObserver;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::equals_visitor::EqualsVisitor;
use crate::com::github::javaparser::ast::visitor::hash_code_visitor::HashCodeVisitor;
use crate::com::github::javaparser::ast::visitor::visitable::Visitable;
use crate::com::github::javaparser::metamodel::internal_property::InternalProperty;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel;
use crate::com::github::javaparser::printer::configurable_printer::ConfigurablePrinter;
use crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter;
use crate::com::github::javaparser::printer::printer::Printer;
use crate::com::github::javaparser::printer::configuration::default_configuration_option::DefaultConfigurationOption;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::DefaultPrinterConfiguration;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::ArrayList;
use java::util::Collections;
use java::util::Comparator;
use java::util::IdentityHashMap;
use java::util::Iterator;
use java::util::LinkedList;
use java::util::List;
use java::util::Optional;
use java::util::Queue;
use java::util::Set;
use java::util::Spliterators;
use java::util::Stack;
use java::util::function::Consumer;
use java::util::function::Function;
use java::util::function::Predicate;
use java::util::stream::Stream;
use java::util::stream::StreamSupport;

/// Base class for all nodes of the abstract syntax tree.
/// <h2>Construction</h2>
/// <p>The tree is built by instantiating the required nodes, then adding them to other nodes.
/// If it is the parser who is building the tree, it will use the largest constructor,
/// the one with "range" as the first parameter.
/// If you want to manually instantiate nodes, we suggest to...
/// <ul>
/// <li>use a convenience method, like "addStatement(...)", or if none are available...</li>
/// <li>use a convenient constructor, like ClassOrInterfaceType(String name), or if none are available...</li>
/// <li>use the default constructor.</li>
/// <li>Alternatively, use one of the JavaParser.parse(snippet) methods.</li>
/// </ul>
/// ... and use the various methods on the node to initialize it further, if needed.
/// <h2>Parent/child</h2>
/// <p>The parent node field is managed automatically and can be seen as read only.
/// Note that there is only one parent,
/// and trying to use the same node in two places will lead to unexpected behaviour.
/// It is advised to clone() a node before moving it around.
/// <h2>Comments</h2>
/// <p>Each Node can have one associated comment which describes it and
/// a number of "orphan comments" which it contains but are not specifically
/// associated to any child.
/// <h2>Positions</h2>
/// <p>When the parser creates nodes, it sets their source code position in the "range" field.
/// When you manually instantiate nodes, their range is not set.
/// The top left character is position 1, 1.
/// Note that since this is an <i>abstract</i> syntax tree,
/// it leaves out a lot of text from the original source file,
/// like where braces or comma's are exactly.
/// Therefore there is no position information on everything in the original source file.
/// <h2>Observers</h2>
/// <p>It is possible to add observers to the tree.
/// Any change in the tree is sent as an event to any observers watching.
/// <h2>Visitors</h2>
/// <p>The most comfortable way of working with an abstract syntax tree is using visitors.
/// You can use one of the visitors in the visitor package, or extend one of them.
/// A visitor can be "run" by calling accept on a node:
/// <pre>node.accept(visitor, argument);</pre>
/// where argument is an object of your choice (often simply null.)
/// @author Julio Vilmar Gesser
pub struct Node {
	range: crate::com::github::javaparser::range::Range,
	token_range: crate::com::github::javaparser::token_range::TokenRange,
	parent_node: crate::com::github::javaparser::ast::node::Node,
	child_nodes: java::util::ArrayList,
	orphan_comments: java::util::ArrayList,
	data: java::util::IdentityHashMap,
	comment: crate::com::github::javaparser::ast::comments::comment::Comment,
	observers: java::util::ArrayList,
	parsed: crate::com::github::javaparser::ast::node::Parsedness,
}

impl Node {
	const LEVELS_TO_EXPLORE: i32 = 3;

	pub const ABSOLUTE_BEGIN_LINE: i32 = crate::com::github::javaparser::position::Position::ABSOLUTE_BEGIN_LINE;

	pub const ABSOLUTE_END_LINE: i32 = crate::com::github::javaparser::position::Position::ABSOLUTE_END_LINE;

	fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
		let mut self_ = Node {
			range: null,
			token_range: null,
			parent_node: null,
			child_nodes: null,
			orphan_comments: null,
			data: null,
			comment: null,
			observers: null,
			parsed: Parsedness::Parsed,
		};

		self_.set_token_range(token_range);
		self_
	}

	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self) {}

	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer {
		return self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer());
	}

	/*
	     * Return the printer initialized with the specified configuration
	     */
	fn get_printer(&self, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::printer::Printer {
		return self.find_compilation_unit().map(|c| c.get_printer(configuration)?).orElseGet(|| self.create_default_printer(configuration));
	}

	fn create_default_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer {
		return self.create_default_printer(&self.get_default_printer_configuration());
	}

	fn create_default_printer(&self, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::printer::Printer {
		return DefaultPrettyPrinter::new(configuration);
	}

	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		return DefaultPrinterConfiguration::new();
	}

	/// This is a comment associated with this node.
	/// @return comment property
	pub fn get_comment(&self) -> java::util::Optional {
		return Optional::ofNullable(self.comment);
	}

	/// @return the range of characters in the source code that this node covers.
	pub fn get_range(&self) -> java::util::Optional {
		return Optional::ofNullable(self.range);
	}

	/// @return the range of tokens that this node covers.
	pub fn get_token_range(&self) -> java::util::Optional {
		return Optional::ofNullable(self.token_range);
	}

	pub fn set_token_range(&mut self, token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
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
	pub fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::ast::node::Node {
		if self.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.range, range);
		self.range = range;
		return self;
	}

	/// Use this to store additional information to this node.
	/// @param comment to be set
	pub fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		if self.comment == comment {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, self.comment, comment);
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
	pub fn set_line_comment(&mut self, comment: &java::lang::String) -> crate::com::github::javaparser::ast::node::Node {
		return self.set_comment(LineComment::new(comment))?;
	}

	/// Use this to store additional information to this node.
	/// @param comment to be set
	pub fn set_block_comment(&mut self, comment: &java::lang::String) -> crate::com::github::javaparser::ast::node::Node {
		return self.set_comment(BlockComment::new(comment))?;
	}

	/// @return pretty printed source code for this node and its children.
	pub fn to_string(&self) -> java::lang::String {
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
	/// Formatting can be configured with parameter PrinterConfiguration.
	pub fn to_string(&self, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> java::lang::String {
		let printer: Printer = self.get_printer()?;
		if !(java::lang::instance_of::<ConfigurablePrinter>(printer)) {
			return printer.print(self);
		}
		let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
		// save the current configuration
		let previous_configuration: PrinterConfiguration = configurable_printer.get_configuration();
		// print with the new configuration
		let result: String = self.get_printer(configuration)?.print(self);
		// restore the previous printer configuration (issue 4163)
		configurable_printer.set_configuration(previous_configuration);
		return result;
	}

	pub fn hash_code(&self) -> i32 {
		return HashCodeVisitor::hash_code(self);
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if !(java::lang::instance_of::<Node>(obj)) {
			return false;
		}
		return EqualsVisitor::equals(self, obj as Node);
	}

	pub fn get_parent_node(&self) -> java::util::Optional {
		return Optional::ofNullable(self.parent_node);
	}

	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	pub fn get_child_nodes(&self) -> java::util::List {
		return java::util::Collections::unmodifiableList(self.child_nodes);
	}

	pub fn add_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}

	pub fn remove_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		let removed: bool = self.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, comment, null);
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
	pub fn get_orphan_comments(&self) -> java::util::List {
		return java::util::Collections::unmodifiableList(self.orphan_comments);
	}

	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	pub fn get_all_contained_comments(&self) -> java::util::List {
		let comments: List = LinkedList::new(self.orphan_comments);
		for child in self.get_child_nodes() {
			child.get_comment().ifPresent(comments::add);
			comments.addAll(&child.get_all_contained_comments());
		}
		return comments;
	}

	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	pub fn set_parent_node(&mut self, new_parent_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		if new_parent_node == self.parent_node {
			return self;
		}
		self.observers.forEach(|o| o.parent_change(self, self.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList = self.parent_node.childNodes;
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

	fn set_as_parent_node_of(&self, child_node: &crate::com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}

	pub fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class) {
		self.find_ancestor(java::lang::class_of::<CompilationUnit>()).if_present(|p| p.add_import(clazz));
	}

	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	pub fn get_child_nodes_by_type<N>(&self, clazz: &java::lang::Class) -> java::util::List {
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
	pub fn get_nodes_by_type<N>(&self, clazz: &java::lang::Class) -> java::util::List {
		return self.get_child_nodes_by_type(clazz);
	}

	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	pub fn get_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> M {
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
	pub fn find_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> java::util::Optional {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}

	/// This method was added to support the clone method.
	/// @return all known data keys.
	pub fn get_data_keys(&self) -> java::util::Set {
		if self.data == null {
			return java::util::Collections::emptySet();
		}
		return self.data.keySet();
	}

	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	pub fn set_data<M>(&mut self, key: &crate::com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.data == null {
			self.data = IdentityHashMap::new();
		}
		self.data.put(key, object);
	}

	/// @return does this node have data for this key?
	/// @see DataKey
	pub fn contains_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.data == null {
			return false;
		}
		return self.data.containsKey(key);
	}

	/// Remove data by key.
	/// @see DataKey
	pub fn remove_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) {
		if self.data != null {
			self.data.remove(key);
		}
	}

	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	pub fn remove(&mut self) -> bool {
		if self.parent_node == null {
			return false;
		}
		return self.parent_node.remove(self);
	}

	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	pub fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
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
	pub fn remove_forced(&mut self) {
		if !self.remove() {
			self.get_parent_node().ifPresent(Node::remove);
		}
	}

	pub fn get_parent_node_for_children(&self) -> crate::com::github::javaparser::ast::node::Node {
		return self;
	}

	fn set_as_parent_node_of(&self, list: &crate::com::github::javaparser::ast::node_list::NodeList) {
		if list != null {
			list.set_parent_node(&self.get_parent_node_for_children());
		}
	}

	pub fn notify_property_change<P>(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: P, new_value: P) {
		self.observers.forEach(|o| o.property_change(self, property, old_value, new_value));
	}

	pub fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.observers.remove(observer);
		self.observers.trimToSize();
	}

	pub fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.observers.contains(observer) {
			self.observers.add(observer);
		}
	}

	/// Register a new observer for the given node. Depending on the mode specified also descendants, existing
	/// and new, could be observed. For more details see <i>ObserverRegistrationMode</i>.
	pub fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver, mode: &crate::com::github::javaparser::ast::node::ObserverRegistrationMode) /* thrown(java.lang.IllegalArgumentException | java.lang.UnsupportedOperationException) */ {
		if mode == null {
			return Err(IllegalArgumentException::new("Mode should be not null"));
		}
		match mode {
			ObserverRegistrationMode::JustThisNode => {
				self.register(observer);
			},
			ObserverRegistrationMode::ThisNodeAndExistingDescendants => {
				self.register_for_subtree(observer);
			},
			ObserverRegistrationMode::SelfPropagating => {
				self.register_for_subtree(&PropagatingAstObserver::transform_in_propagating_observer(observer));
			},
			_ => {
				return Err(UnsupportedOperationException::new("This mode is not supported: " + mode));
			}
		}
	}

	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	pub fn register_for_subtree(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) /* thrown(java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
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

	pub fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool {
		return self.observers.contains(observer);
	}

	pub fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.comment != null {
			if node == self.comment {
				self.remove_comment();
				return true;
			}
		}
		return false;
	}

	pub fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node {
		return self.set_comment(null as Comment)?;
	}

	pub fn clone(&self) -> crate::com::github::javaparser::ast::node::Node {
		return self.accept(CloneVisitor::new(), null) as Node;
	}

	/// @return get JavaParser specific node introspection information.
	pub fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel {
		return crate::com::github::javaparser::metamodel::java_parser_meta_model::nodeMetaModel;
	}

	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	pub fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness {
		return self.parsed;
	}

	/// Used by the parser to flag unparsable nodes.
	pub fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.parsed = parsed;
		return self;
	}

	pub fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.comment != null {
			if node == self.comment {
				self.set_comment(replacement_node as Comment)?;
				return true;
			}
		}
		return false;
	}

	/// Finds the root node of this AST by finding the topmost parent.
	pub fn find_root_node(&self) -> crate::com::github::javaparser::ast::node::Node {
		let mut n: Node = self;
		while n.get_parent_node().isPresent() {
			n = n.get_parent_node().get();
		}
		return n;
	}

	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	pub fn find_compilation_unit(&self) -> java::util::Optional {
		let root_node: Node = self.find_root_node();
		if java::lang::instance_of::<CompilationUnit>(root_node) {
			return Optional::of(root_node as CompilationUnit);
		}
		return Optional::empty();
	}

	pub fn get_line_ending_style_or_default(&self, default_line_separator: &crate::com::github::javaparser::utils::line_separator::LineSeparator) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
		if self.get_line_ending_style().is_standard_eol() {
			return self.get_line_ending_style();
		}
		return default_line_separator;
	}

	pub fn get_line_ending_style(&self) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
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

	pub fn get_symbol_resolver(&self) -> crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver {
		return self.find_compilation_unit().map(|cu| {
			if cu.contains_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY) {
				return cu.get_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY)?;
			}
			return Err(IllegalStateException::new("Symbol resolution not configured: to configure consider setting a SymbolResolver in the ParserConfiguration"));
		}).orElseThrow(|| IllegalStateException::new("The node is not inserted in a CompilationUnit"));
	}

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

	fn tree_iterable(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::lang::Iterable {
		return || self.tree_iterator(traversal)?;
	}

	/// Make a stream of nodes using traversal algorithm "traversal".
	pub fn stream(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::stream::Stream {
		return StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false);
	}

	/// Make a stream of nodes using pre-order traversal.
	pub fn stream(&self) -> java::util::stream::Stream {
		return StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(TreeTraversal::Preorder)?, NONNULL | DISTINCT), false);
	}

	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	pub fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}

	/// Walks the AST, calling the consumer for every node with pre-order traversal.
	pub fn walk(&self, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		self.walk(TreeTraversal::Preorder, consumer);
	}

	/// Walks the AST with pre-order traversal, calling the consumer for every node of type "nodeType".
	pub fn walk<T>(&self, node_type: &java::lang::Class, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		self.walk(crate::com::github::javaparser::ast::node::TreeTraversal::Preorder, |node| {
			if node_type.isAssignableFrom(&node.getClass()) {
				consumer.accept(&node_type.cast(node));
			}
		})?;
	}

	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	pub fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}

	/// Walks the AST with specified traversal order, returning all nodes of type "nodeType".
	pub fn find_all<T>(&self, node_type: &java::lang::Class, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(traversal, |node| {
			if node_type.isAssignableFrom(&node.getClass()) {
				found.add(&node_type.cast(node));
			}
		})?;
		return found;
	}

	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType" that match the predicate.
	pub fn find_all<T>(&self, node_type: &java::lang::Class, predicate: &java::util::function::Predicate) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, |n| {
			if predicate.test(n) {
				found.add(n);
			}
		})?;
		return found;
	}

	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	pub fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}

	/// Walks the AST with pre-order traversal, returning the first node of type "nodeType" or empty() if none is found.
	pub fn find_first<N>(&self, node_type: &java::lang::Class) -> java::util::Optional {
		return self.find_first(crate::com::github::javaparser::ast::node::TreeTraversal::Preorder, |node| {
			if node_type.isAssignableFrom(&node.getClass()) {
				return Optional::of(&node_type.cast(node));
			}
			return Optional::empty();
		});
	}

	/// Walks the AST with pre-order traversal, returning the first node of type "nodeType" that matches "predicate" or empty() if none is
	/// found.
	pub fn find_first<N>(&self, node_type: &java::lang::Class, predicate: &java::util::function::Predicate) -> java::util::Optional {
		return self.find_first(crate::com::github::javaparser::ast::node::TreeTraversal::Preorder, |node| {
			if node_type.isAssignableFrom(&node.getClass()) {
				/* final */ let cast_node: N = node_type.cast(node);
				if predicate.test(cast_node) {
					return Optional::of(cast_node);
				}
			}
			return Optional::empty();
		})?;
	}

	/*
	     * Find a node by a range. The search is performed on the current node and its children.
	     */
	pub fn find_by_range(&self, range: &crate::com::github::javaparser::range::Range) -> java::util::Optional {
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
	pub fn is_ancestor_of(&self, descendant: &crate::com::github::javaparser::ast::node::Node) -> bool {
		return self != descendant && self.find_first(java::lang::class_of::<Node>(), |n| n == descendant)?.isPresent();
	}

	/*
	     * Returns true if the node has an (optional) scope expression eg. method calls (object.method())
	     */
	pub fn has_scope(&self) -> bool {
		return (java::lang::class_of::<NodeWithOptionalScope>().isAssignableFrom(&self.getClass()) && (self as NodeWithOptionalScope).get_scope().isPresent()) || (java::lang::class_of::<NodeWithScope>().isAssignableFrom(&self.getClass()) && (self as NodeWithScope).get_scope() != null);
	}

	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	pub fn is_phantom(&self) -> bool {
		return self.is_phantom(self);
	}

	fn is_phantom(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if !node.contains_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY) {
			let res: bool = (node.get_parent_node().isPresent() && node.get_parent_node().get().has_range() && node.has_range() && !node.get_parent_node().get().get_range().get().contains(&node.get_range().get()) || self.in_phantom_node(node, crate::com::github::javaparser::ast::node::Node::LEVELS_TO_EXPLORE));
			node.set_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY, res);
		}
		return node.get_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY)?;
	}

	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(&self, node: &crate::com::github::javaparser::ast::node::Node, levels: i32) -> bool {
		return node.get_parent_node().isPresent() && (self.is_phantom(&node.get_parent_node().get())? || self.in_phantom_node(&node.get_parent_node().get(), levels - 1)?);
	}
}

impl java::lang::Cloneable for Node {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for Node {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for Node {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for Node {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for Node {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for Node {}

pub static NODE_BY_BEGIN_POSITION: java::util::Comparator = |a, b| {
	if a.has_range() && b.has_range() {
		return a.get_range().get().begin.compare_to(b.get_range().get().begin);
	}
	if a.has_range() || b.has_range() {
		if a.has_range() {
			return 1;
		}
		return -1;
	}
	return 0;
};

static prettyPrinterNoCommentsConfiguration: crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration = DefaultPrinterConfiguration::new().remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments));

pub static SYMBOL_RESOLVER_KEY: crate::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static LINE_SEPARATOR_KEY: crate::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static PRINTER_KEY: crate::com::github::javaparser::ast::data_key::DataKey = Anon::new();

static PHANTOM_KEY: crate::com::github::javaparser::ast::data_key::DataKey = Anon::new();

/// Different registration mode for observers on nodes.
pub enum ObserverRegistrationMode {
	JustThisNode,
	ThisNodeAndExistingDescendants,
	SelfPropagating
}

pub enum Parsedness {
	Parsed,
	Unparsable
}

pub enum TreeTraversal {
	Preorder,
	Breadthfirst,
	Postorder,
	Parents,
	DirectChildren
}

/// Performs a breadth-first node traversal starting with a given node.
/// @see <a href="https://en.wikipedia.org/wiki/Breadth-first_search">Breadth-first traversal</a>
pub struct BreadthFirstIterator {
	queue: java::util::Queue,
}

impl BreadthFirstIterator {
	pub fn new(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::BreadthFirstIterator {
		let mut self_ = BreadthFirstIterator {
			queue: null,
		};

		self_.queue.add(node);
		self_
	}

	pub fn has_next(&self) -> bool {
		return !self.queue.isEmpty();
	}

	pub fn next(&self) -> crate::com::github::javaparser::ast::node::Node {
		let next: Node = self.queue.remove();
		self.queue.addAll(&next.get_child_nodes());
		return next;
	}
}

impl java::util::Iterator for BreadthFirstIterator {}

/// Performs a simple traversal over all nodes that have the passed node as their parent.
pub struct DirectChildrenIterator {
	children_iterator: java::util::Iterator,
}

impl DirectChildrenIterator {
	pub fn new(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::DirectChildrenIterator {
		let mut self_ = DirectChildrenIterator {
			children_iterator: null,
		};

		self_.children_iterator = node.get_child_nodes().iterator();
		self_
	}

	pub fn has_next(&self) -> bool {
		return self.children_iterator.hasNext();
	}

	pub fn next(&self) -> crate::com::github::javaparser::ast::node::Node {
		return self.children_iterator.next();
	}
}

impl java::util::Iterator for DirectChildrenIterator {}

/// Iterates over the parent of the node, then the parent's parent, then the parent's parent's parent, until running
/// out of parents.
pub struct ParentsVisitor {
	node: crate::com::github::javaparser::ast::node::Node,
}

impl ParentsVisitor {
	pub fn new(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::ParentsVisitor {
		let mut self_ = ParentsVisitor {
			node: null,
		};

		self_.node = node;
		self_
	}

	pub fn has_next(&self) -> bool {
		return self.node.get_parent_node().isPresent();
	}

	pub fn next(&mut self) -> crate::com::github::javaparser::ast::node::Node {
		self.node = self.node.get_parent_node().orElse(null);
		return self.node;
	}
}

impl java::util::Iterator for ParentsVisitor {}

/// Performs a pre-order (or depth-first) node traversal starting with a given node.
/// @see <a href="https://en.wikipedia.org/wiki/Pre-order">Pre-order traversal</a>
pub struct PreOrderIterator {
	stack: java::util::Stack,
}

impl PreOrderIterator {
	pub fn new(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::PreOrderIterator {
		let mut self_ = PreOrderIterator {
			stack: null,
		};

		self_.stack.add(node);
		self_
	}

	pub fn has_next(&self) -> bool {
		return !self.stack.isEmpty();
	}

	pub fn next(&self) -> crate::com::github::javaparser::ast::node::Node {
		let next: Node = self.stack.pop();
		let children: List = next.get_child_nodes();
		{
			let mut i: i32 = children.size() - 1;
			while i >= 0 {
				self.stack.add(&children.get(i));
				i -= 1;
			}
		}
		return next;
	}
}

impl java::util::Iterator for PreOrderIterator {}

/// Performs a post-order (or leaves-first) node traversal starting with a given node.
/// @see <a href="https://en.wikipedia.org/wiki/Post-order">Post-order traversal</a>
pub struct PostOrderIterator {
	stack: java::util::Stack,
}

impl PostOrderIterator {
	pub fn new(root: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::PostOrderIterator {
		let mut self_ = PostOrderIterator {
			stack: null,
		};

		self_.stack.push(Level::new(&Collections::singletonList(root)));
		self_
	}

	pub fn has_next(&self) -> bool {
		return !self.stack.empty();
	}

	pub fn next(&self) -> crate::com::github::javaparser::ast::node::Node {
		while true {
			let state: Level = self.stack.peek();
			if state.is_current_expanded() {
				return self.get_next_and_cleanup_stack(state);
			}
			self.expand(state);
		}
	}

	fn get_next_and_cleanup_stack(&self, state: &crate::com::github::javaparser::ast::node::Level) -> crate::com::github::javaparser::ast::node::Node {
		let result: Node = state.get_current();
		state.go_to_next();
		self.cleanup_stack(state);
		return result;
	}

	fn cleanup_stack(&self, state: &crate::com::github::javaparser::ast::node::Level) {
		if !state.done() {
			self.stack.pop();
		}
	}

	fn expand(&self, state: &crate::com::github::javaparser::ast::node::Level) {
		let children: List = state.get_current().get_child_nodes();
		if !children.isEmpty() {
			self.stack.push(Level::new(children));
		}
		state.set_current_expanded();
	}
}

impl java::util::Iterator for PostOrderIterator {}

/// Represents a level in the traversal stack during the post-order iteration. A level consists of a list of
/// siblings to be traversed, an index indicating the current node, and a flag to indicate if the current node
/// has been expanded, i.e., if its children have been processed.
struct Level {
	nodes: java::util::List,
	index: i32,
	expanded: bool,
}

impl Level {
	pub fn new(nodes: &java::util::List) -> crate::com::github::javaparser::ast::node::Level {
		let mut self_ = Level {
			nodes: null,
			index: 0,
			expanded: false,
		};

		self_.nodes = nodes;
		self_
	}

	/// Returns {@code true} if the last node was reached.
	/// @return {@code true} if the last node was reached
	pub fn done(&self) -> bool {
		return self.index < self.nodes.size();
	}

	/// Returns the current node.
	/// @return the current node
	pub fn get_current(&self) -> crate::com::github::javaparser::ast::node::Node {
		return self.nodes.get(self.index);
	}

	/// Sets the next node as the current node.
	pub fn go_to_next(&mut self) {
		self.index += 1;
		self.expanded = false;
	}

	/// Marks the current node as expanded.
	pub fn set_current_expanded(&mut self) {
		self.expanded = true;
	}

	/// Returns {@code true} if the current node was expanded.
	/// @return {@code true} if the current node was expanded
	pub fn is_current_expanded(&self) -> bool {
		return self.expanded;
	}
}