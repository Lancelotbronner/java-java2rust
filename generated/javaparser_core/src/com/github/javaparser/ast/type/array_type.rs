use crate::com::github::javaparser::ast::node_list::NodeList::nodeList;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::all_fields_constructor::AllFieldsConstructor;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::array_type_meta_model::ArrayTypeMetaModel;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::resolution::context::Context;
use crate::com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::utils::pair::Pair;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;
use java::util::function::Consumer;

/// To indicate that a type is an array, it gets wrapped in an ArrayType for every array level it has.
/// So, int[][] becomes ArrayType(ArrayType(int)).
pub trait ArrayType: crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn get_component_type(&self) -> crate::com::github::javaparser::ast::r#type::r#type::Type;
	fn set_component_type(&mut self, component_type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType;
	fn get_origin(&self) -> crate::com::github::javaparser::ast::r#type::array_type::Origin;
	fn set_origin(&mut self, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType;
	fn convert_to_usage(&self, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}

pub struct ArrayType {
	base: crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType,
	component_type: crate::com::github::javaparser::ast::r#type::r#type::Type,
	origin: crate::com::github::javaparser::ast::r#type::array_type::Origin,
}

impl crate::com::github::javaparser::ast::node::Node for ArrayType {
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
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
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
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.base.base.annotations.size() {
			if self.base.base.annotations.get(i) == node {
				self.base.base.annotations.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if node == self.component_type {
			self.set_component_type(replacement_node as Type)?;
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
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.base.base.annotations.size() {
			if self.base.base.annotations.get(i) == node {
				self.base.base.annotations.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType { self.accept(CloneVisitor::new(), null) as ArrayType }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::array_type_meta_model::ArrayTypeMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::arrayTypeMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness { self.base.base.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.base.base.base.parsed = parsed;
		return self;
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if node == self.component_type {
			self.set_component_type(replacement_node as Type)?;
			return true;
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

impl crate::com::github::javaparser::ast::r#type::r#type::Type for ArrayType {
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.base.base.annotations }
	fn get_annotation(&self, i: i32) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr { self.get_annotations().get(i) }
	fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType { self.base.set_annotations(annotations) as ArrayType }
	/// Finds the element type, meaning: the type without ArrayTypes around it.
	/// <p>
	/// In "{@code int[] a[];}", the element type is int.
	fn get_element_type(&self) -> crate::com::github::javaparser::ast::r#type::r#type::Type { self.get_component_type().get_element_type() }
	/// returns the array level that is 0 for non array type.
	fn get_array_level(&self) -> i32 { 1 + self.get_component_type().get_array_level() }
	fn to_descriptor(&self) -> java::lang::String {
		let sb: StringBuffer = StringBuffer::new();
		sb.append("[");
		sb.append(&self.component_type.to_descriptor());
		return sb.toString();
	}
	fn as_string(&self) -> java::lang::String { self.component_type.as_string() + "[]" }
	fn is_array_type(&self) -> bool { true }
	fn as_array_type(&self) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType { self }
	fn is_class_or_interface_type(&self) -> bool { false }
	fn as_class_or_interface_type(&self) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ClassOrInterfaceType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_intersection_type(&self) -> bool { false }
	fn as_intersection_type(&self) -> crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not IntersectionType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_primitive_type(&self) -> bool { false }
	fn as_primitive_type(&self) -> crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not PrimitiveType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_reference_type(&self) -> bool { true }
	fn as_reference_type(&self) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType { self }
	fn is_type_parameter(&self) -> bool { false }
	fn as_type_parameter(&self) -> crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypeParameter, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_union_type(&self) -> bool { false }
	fn as_union_type(&self) -> crate::com::github::javaparser::ast::r#type::union_type::UnionType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not UnionType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_unknown_type(&self) -> bool { false }
	fn as_unknown_type(&self) -> crate::com::github::javaparser::ast::r#type::unknown_type::UnknownType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not UnknownType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_void_type(&self) -> bool { false }
	fn as_void_type(&self) -> crate::com::github::javaparser::ast::r#type::void_type::VoidType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not VoidType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_wildcard_type(&self) -> bool { false }
	fn as_wildcard_type(&self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not WildcardType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_array_type(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_class_or_interface_type(&self, action: &java::util::function::Consumer) {}
	fn if_intersection_type(&self, action: &java::util::function::Consumer) {}
	fn if_primitive_type(&self, action: &java::util::function::Consumer) {}
	fn if_reference_type(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_type_parameter(&self, action: &java::util::function::Consumer) {}
	fn if_union_type(&self, action: &java::util::function::Consumer) {}
	fn if_unknown_type(&self, action: &java::util::function::Consumer) {}
	fn if_void_type(&self, action: &java::util::function::Consumer) {}
	fn if_wildcard_type(&self, action: &java::util::function::Consumer) {}
	fn resolve(&self) -> crate::com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType { self.get_symbol_resolver()?.to_resolved_type(self, java::lang::class_of::<ResolvedArrayType>()) }
	fn to_array_type(&self) -> java::util::Optional { Optional::of(self) }
	fn to_class_or_interface_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_intersection_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_primitive_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_reference_type(&self) -> java::util::Optional { Optional::of(self) }
	fn to_type_parameter(&self) -> java::util::Optional { Optional::empty() }
	fn to_union_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_unknown_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_void_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_wildcard_type(&self) -> java::util::Optional { Optional::empty() }
	fn is_var_type(&self) -> bool { false }
	fn as_var_type(&self) -> crate::com::github::javaparser::ast::r#type::var_type::VarType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not VarType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_var_type(&self) -> java::util::Optional { Optional::empty() }
	fn if_var_type(&self, action: &java::util::function::Consumer) {}
}

impl crate::com::github::javaparser::ast::r#type::array_type::ArrayType for ArrayType {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_component_type(&self) -> crate::com::github::javaparser::ast::r#type::r#type::Type { self.component_type }
	fn set_component_type(&mut self, component_type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(component_type)?;
		if component_type == self.componentType {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ComponentType, self.componentType, component_type);
		if self.componentType != null {
			self.componentType.set_parent_node(null);
		}
		self.componentType = component_type;
		self.set_as_parent_node_of(component_type);
		return self;
	}
	fn get_origin(&self) -> crate::com::github::javaparser::ast::r#type::array_type::Origin { self.origin }
	fn set_origin(&mut self, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(origin)?;
		if origin == self.origin {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Origin, self.origin, origin);
		self.origin = origin;
		return self;
	}
	fn convert_to_usage(&self, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType { ResolvedArrayType::new(&self.get_component_type().convert_to_usage(context)) }
}

impl ArrayType {
	pub fn new(component_type: &crate::com::github::javaparser::ast::r#type::r#type::Type, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType {
		let mut self_ = ArrayType::new(null, component_type, origin, annotations);
		self_
	}

	pub fn new(r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, annotations: &[crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr]) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType {
		let mut self_ = ArrayType::new(r#type, crate::com::github::javaparser::ast::r#type::array_type::Origin::Type, &crate::com::github::javaparser::ast::node_list::NodeList::node_list(annotations));
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, component_type: &crate::com::github::javaparser::ast::r#type::r#type::Type, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType {
		let mut self_ = ArrayType {
			base: ReferenceType::new(token_range, annotations),
			component_type: null,
			origin: null,
		};

		self_.set_component_type(component_type);
		self_.set_origin(origin);
		self_.custom_initialization();
		self_
	}

	/// Takes lists of arrayBracketPairs, assumes the lists are ordered outer to inner and the pairs are ordered left to
	/// right. The type gets wrapped in ArrayTypes so that the outermost ArrayType corresponds to the leftmost
	/// ArrayBracketPair in the first list.
	pub fn wrap_in_array_types(r#type: &mut crate::com::github::javaparser::ast::r#type::r#type::Type, array_bracket_pair_lists: &[java::util::List]) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let mut outer_most_token_range: TokenRange = null;
		{
			let mut i: i32 = array_bracket_pair_lists.length - 1;
			while i >= 0 {
				/* final */ let array_bracket_pair_list: List = array_bracket_pair_lists[i];
				if array_bracket_pair_list != null {
					{
						let mut j: i32 = array_bracket_pair_list.size() - 1;
						while j >= 0 {
							let pair: ArrayBracketPair = array_bracket_pair_list.get(j);
							if r#type.get_token_range().isPresent() && pair.get_token_range().isPresent() {
								let current_token_range: TokenRange = TokenRange::new(&r#type.get_token_range().get().get_begin(), &pair.get_token_range().get().get_end());
								// The end range must be equals to the last array bracket pair in the list
								// in the example below:
								// Long[][]
								//        ^
								//        |
								// this is the outermost range for the ArrayType
								outer_most_token_range = crate::com::github::javaparser::ast::r#type::array_type::ArrayType::get_outer_most_token_range(current_token_range, outer_most_token_range);
							}
							r#type = ArrayType::new(outer_most_token_range, r#type, &pair.get_origin(), &pair.get_annotations());
							j -= 1;
						}
					}
				}
				i -= 1;
			}
		}
		return r#type;
	}

	/*
	     * Returns a {@code TokenRange} with the outermost ending token
	     */
	fn get_outer_most_token_range(token_range1: &crate::com::github::javaparser::token_range::TokenRange, token_range2: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::token_range::TokenRange {
		if token_range2 == null {
			return token_range1;
		}
		if token_range1.get_end().get_range().get().is_after(&token_range2.get_end().get_range().get()) {
			return token_range1;
		}
		return TokenRange::new(&token_range1.get_begin(), &token_range2.get_end());
	}

	/// Takes a type that may be an ArrayType. Unwraps ArrayTypes until the element type is found.
	/// @return a pair of the element type, and the unwrapped ArrayTypes, if any.
	pub fn unwrap_array_types(r#type: &mut crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::utils::pair::Pair {
		/* final */ let array_bracket_pairs: List = ArrayList::new(0);
		while java::lang::instance_of::<ArrayType>(r#type) {
			let array_type: ArrayType = r#type as ArrayType;
			array_bracket_pairs.add(ArrayBracketPair::new(&r#type.get_token_range().orElse(null), &array_type.get_origin(), &array_type.get_annotations()));
			r#type = array_type.get_component_type();
		}
		return Pair::new(r#type, array_bracket_pairs);
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for ArrayType {}

impl java::lang::Cloneable for ArrayType {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for ArrayType {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for ArrayType {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for ArrayType {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for ArrayType {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for ArrayType {}

impl crate::com::github::javaparser::resolution::resolvable::Resolvable for ArrayType {}

impl crate::com::github::javaparser::ast::r#type::convertible_to_usage::ConvertibleToUsage for ArrayType {}

/// The origin of a pair of array brackets [].
pub enum Origin {
	Name,
	Type
}

/// Helper class that stores information about a pair of brackets in a non-recursive way
/// (unlike ArrayType.)
pub struct ArrayBracketPair {
	token_range: crate::com::github::javaparser::token_range::TokenRange,
	annotations: crate::com::github::javaparser::ast::node_list::NodeList = NodeList::new(),
	origin: crate::com::github::javaparser::ast::r#type::array_type::Origin,
}

impl ArrayBracketPair {
	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayBracketPair {
		let mut self_ = ArrayBracketPair {
			token_range: null,
			origin: null,
			..
		};

		self_.set_token_range(token_range);
		self_.set_annotations(annotations);
		self_.set_origin(origin);
		self_
	}

	pub fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		return self.annotations;
	}

	pub fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayBracketPair {
		self.annotations = crate::com::github::javaparser::utils::utils::Utils::assert_not_null(annotations)?;
		return self;
	}

	pub fn set_token_range(&mut self, range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayBracketPair {
		self.tokenRange = range;
		return self;
	}

	pub fn get_token_range(&self) -> java::util::Optional {
		return Optional::ofNullable(self.token_range);
	}

	pub fn get_origin(&self) -> crate::com::github::javaparser::ast::r#type::array_type::Origin {
		return self.origin;
	}

	pub fn set_origin(&mut self, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayBracketPair {
		self.origin = crate::com::github::javaparser::utils::utils::Utils::assert_not_null(origin)?;
		return self;
	}
}