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
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::metamodel::wildcard_type_meta_model::WildcardTypeMetaModel;
use crate::com::github::javaparser::resolution::context::Context;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard;
use java::util::Optional;
use java::util::function::Consumer;

/// A wildcard type argument. Examples:
/// <br>{@code void printCollection(Collection<}<b>{@code ?}</b>{@code > c) { ... }}
/// <br>{@code boolean addAll(Collection<}<b>{@code ? extends E}</b>{@code > c)}
/// <br>{@code Reference(T referent, ReferenceQueue<}<b>{@code ? super T}</b>{@code > queue)}
/// @author Julio Vilmar Gesser
pub trait WildcardType: crate::com::github::javaparser::ast::r#type::r#type::Type {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn get_extended_type(&self) -> java::util::Optional;
	fn get_super_type(&self) -> java::util::Optional;
	/// Sets the extended type
	/// @param extendedType the extends, can be null
	/// @return this, the WildcardType
	fn set_extended_type(&mut self, extended_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
	/// Sets the supertype
	/// @param superType the super, can be null
	/// @return this, the WildcardType
	fn set_super_type(&mut self, super_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
	fn remove_extended_type(&mut self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
	fn remove_super_type(&mut self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
	/// Convert a {@link WildcardType} into a {@link ResolvedType}.
	/// @param wildcardType  The wildcard type to be converted.
	/// @param context       The current context.
	/// @return The type resolved.
	fn convert_to_usage(&self, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}

pub struct WildcardType {
	base: crate::com::github::javaparser::ast::r#type::r#type::Type,
	extended_type: crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType,
	super_type: crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType,
}

impl crate::com::github::javaparser::ast::node::Node for WildcardType {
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
		if self.extended_type != null {
			if node == self.extended_type {
				self.remove_extended_type();
				return true;
			}
		}
		if self.super_type != null {
			if node == self.super_type {
				self.remove_super_type();
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.extended_type != null {
			if node == self.extended_type {
				self.set_extended_type(replacement_node as ReferenceType);
				return true;
			}
		}
		if self.super_type != null {
			if node == self.super_type {
				self.set_super_type(replacement_node as ReferenceType);
				return true;
			}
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
		if self.extended_type != null {
			if node == self.extended_type {
				self.remove_extended_type();
				return true;
			}
		}
		if self.super_type != null {
			if node == self.super_type {
				self.remove_super_type();
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType { self.accept(CloneVisitor::new(), null) as WildcardType }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::wildcard_type_meta_model::WildcardTypeMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::wildcardTypeMetaModel }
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
		if self.extended_type != null {
			if node == self.extended_type {
				self.set_extended_type(replacement_node as ReferenceType);
				return true;
			}
		}
		if self.super_type != null {
			if node == self.super_type {
				self.set_super_type(replacement_node as ReferenceType);
				return true;
			}
		}
		return self.base.replace(node, replacement_node)?;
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

impl crate::com::github::javaparser::ast::r#type::r#type::Type for WildcardType {
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.base.annotations }
	fn get_annotation(&self, i: i32) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr { self.get_annotations().get(i) }
	fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType { self.base.set_annotations(annotations)? as WildcardType }
	/// Finds the element type, meaning: the type without ArrayTypes around it.
	/// <p>
	/// In "{@code int[] a[];}", the element type is int.
	fn get_element_type(&self) -> crate::com::github::javaparser::ast::r#type::r#type::Type { self }
	/*
	     * returns the array level that is 0 for non array type.
	     */
	fn get_array_level(&self) -> i32 { 0 }
	fn to_descriptor(&self) -> java::lang::String { "" }
	fn as_string(&self) -> java::lang::String {
		let str: StringBuilder = StringBuilder::new("?");
		self.get_extended_type().ifPresent(|t| str.append(" extends ").append(&t.as_string()));
		self.get_super_type().ifPresent(|t| str.append(" super ").append(&t.as_string()));
		return str.toString();
	}
	fn is_array_type(&self) -> bool { false }
	fn as_array_type(&self) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayType, it is %s", self, &self.getClass().getSimpleName())));
	}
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
	fn is_reference_type(&self) -> bool { false }
	fn as_reference_type(&self) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ReferenceType, it is %s", self, &self.getClass().getSimpleName())));
	}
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
	fn is_wildcard_type(&self) -> bool { true }
	fn as_wildcard_type(&self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType { self }
	fn if_array_type(&self, action: &java::util::function::Consumer) {}
	fn if_class_or_interface_type(&self, action: &java::util::function::Consumer) {}
	fn if_intersection_type(&self, action: &java::util::function::Consumer) {}
	fn if_primitive_type(&self, action: &java::util::function::Consumer) {}
	fn if_reference_type(&self, action: &java::util::function::Consumer) {}
	fn if_type_parameter(&self, action: &java::util::function::Consumer) {}
	fn if_union_type(&self, action: &java::util::function::Consumer) {}
	fn if_unknown_type(&self, action: &java::util::function::Consumer) {}
	fn if_void_type(&self, action: &java::util::function::Consumer) {}
	fn if_wildcard_type(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn resolve(&self) -> crate::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard { self.get_symbol_resolver()?.to_resolved_type(self, java::lang::class_of::<ResolvedWildcard>()) }
	fn to_array_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_class_or_interface_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_intersection_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_primitive_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_reference_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_type_parameter(&self) -> java::util::Optional { Optional::empty() }
	fn to_union_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_unknown_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_void_type(&self) -> java::util::Optional { Optional::empty() }
	fn to_wildcard_type(&self) -> java::util::Optional { Optional::of(self) }
	fn is_var_type(&self) -> bool { false }
	fn as_var_type(&self) -> crate::com::github::javaparser::ast::r#type::var_type::VarType {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not VarType, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_var_type(&self) -> java::util::Optional { Optional::empty() }
	fn if_var_type(&self, action: &java::util::function::Consumer) {}
}

impl crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType for WildcardType {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_extended_type(&self) -> java::util::Optional { Optional::ofNullable(self.extended_type) }
	fn get_super_type(&self) -> java::util::Optional { Optional::ofNullable(self.super_type) }
	/// Sets the extended type
	/// @param extendedType the extends, can be null
	/// @return this, the WildcardType
	fn set_extended_type(&mut self, extended_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		if extended_type == self.extendedType {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ExtendedType, self.extendedType, extended_type);
		if self.extendedType != null {
			self.extendedType.set_parent_node(null);
		}
		self.extendedType = extended_type;
		self.set_as_parent_node_of(extended_type);
		return self;
	}
	/// Sets the supertype
	/// @param superType the super, can be null
	/// @return this, the WildcardType
	fn set_super_type(&mut self, super_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		if super_type == self.superType {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::SuperType, self.superType, super_type);
		if self.superType != null {
			self.superType.set_parent_node(null);
		}
		self.superType = super_type;
		self.set_as_parent_node_of(super_type);
		return self;
	}
	fn remove_extended_type(&mut self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType { self.set_extended_type(null as ReferenceType) }
	fn remove_super_type(&mut self) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType { self.set_super_type(null as ReferenceType) }
	/// Convert a {@link WildcardType} into a {@link ResolvedType}.
	/// @param wildcardType  The wildcard type to be converted.
	/// @param context       The current context.
	/// @return The type resolved.
	fn convert_to_usage(&self, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if self.get_extended_type().isPresent() && !self.get_super_type().isPresent() {
			// removed (ReferenceTypeImpl)
			return ResolvedWildcard::extends_bound(&self.get_extended_type().get().convert_to_usage(context));
		}
		if !self.get_extended_type().isPresent() && self.get_super_type().isPresent() {
			// removed (ReferenceTypeImpl)
			return ResolvedWildcard::super_bound(&self.get_super_type().get().convert_to_usage(context));
		}
		if !self.get_extended_type().isPresent() && !self.get_super_type().isPresent() {
			return crate::com::github::javaparser::resolution::types::resolved_wildcard::UNBOUNDED;
		}
		return Err(UnsupportedOperationException::new(&self.to_string()?));
	}
}

impl WildcardType {
	pub fn new() -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		let mut self_ = WildcardType::new(null, null, null, NodeList::new());
		self_
	}

	pub fn new(extended_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		let mut self_ = WildcardType::new(null, extended_type, null, NodeList::new());
		self_
	}

	pub fn new(extended_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType, super_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		let mut self_ = WildcardType::new(null, extended_type, super_type, annotations);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, extended_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType, super_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		let mut self_ = WildcardType {
			base: Type::new(token_range, annotations),
			extended_type: null,
			super_type: null,
		};

		self_.set_extended_type(extended_type);
		self_.set_super_type(super_type);
		self_.custom_initialization();
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, extended_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType, super_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		let mut self_ = WildcardType {
			base: Type::new(token_range),
			extended_type: null,
			super_type: null,
		};

		self_.set_extended_type(extended_type);
		self_.set_super_type(super_type);
		self_.custom_initialization();
		self_
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for WildcardType {}

impl java::lang::Cloneable for WildcardType {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for WildcardType {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for WildcardType {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for WildcardType {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for WildcardType {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for WildcardType {}

impl crate::com::github::javaparser::resolution::resolvable::Resolvable for WildcardType {}

impl crate::com::github::javaparser::ast::r#type::convertible_to_usage::ConvertibleToUsage for WildcardType {}