use crate::com::github::javaparser::ast::body::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::*;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use crate::com::github::javaparser::ast::node_types::node_with_extends::NodeWithExtends;
use crate::com::github::javaparser::ast::node_types::node_with_implements::NodeWithImplements;
use crate::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters;
use crate::com::github::javaparser::ast::node_types::modifiers::node_with_abstract_modifier::NodeWithAbstractModifier;
use crate::com::github::javaparser::ast::node_types::modifiers::node_with_final_modifier::NodeWithFinalModifier;
use crate::com::github::javaparser::ast::observer::ast_observer_adapter::AstObserverAdapter;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::class_or_interface_declaration_meta_model::ClassOrInterfaceDeclarationMetaModel;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::resolution::resolvable::Resolvable;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use java::util::Optional;
use java::util::function::Consumer;

/// A definition of a class or interface.<br>{@code class X { ... }}<br>{@code interface X { ... }}
/// @author Julio Vilmar Gesser
pub trait ClassOrInterfaceDeclaration: TypeDeclaration {
	/// For LPP support, the name and modifiers of a compact class must be marked as phantom nodes. This is a
	/// convenience method that updates the PHANTOM_KEY for all relevant nodes when isCompact is changed.
	/// @param newIsCompact the new value of isCompact. Needed because observers are notified of the change
	/// before the value of the field is changed.
	fn process_is_compact_change(&self, new_is_compact: bool);
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &VoidVisitor, arg: A);
	fn get_extended_types(&self) -> NodeList;
	fn get_implemented_types(&self) -> NodeList;
	fn get_permitted_types(&self) -> NodeList;
	fn get_type_parameters(&self) -> NodeList;
	fn is_interface(&self) -> bool;
	fn set_extended_types(&mut self, extended_types: &NodeList) -> ClassOrInterfaceDeclaration;
	fn set_implemented_types(&mut self, implemented_types: &NodeList) -> ClassOrInterfaceDeclaration;
	fn set_permitted_types(&mut self, permitted_types: &NodeList) -> ClassOrInterfaceDeclaration;
	fn set_interface(&mut self, is_interface: bool) -> ClassOrInterfaceDeclaration;
	fn set_type_parameters(&mut self, type_parameters: &NodeList) -> ClassOrInterfaceDeclaration;
	/// @return is this class's parent a LocalClassDeclarationStmt ?
	fn is_local_class_declaration(&self) -> bool;
	/// @return is this an inner class?
	/// NOTE: many people are confused over terminology. Refer to https://docs.oracle.com/javase/tutorial/java/javaOO/nested.html .
	fn is_inner_class(&self) -> bool;
	fn is_compact(&self) -> bool;
	fn set_compact(&mut self, is_compact: bool) -> ClassOrInterfaceDeclaration;
}

pub struct ClassOrInterfaceDeclaration {
	base: TypeDeclaration,
	is_interface: bool,
	is_compact: bool,
	type_parameters: NodeList,
	extended_types: NodeList,
	implemented_types: NodeList,
	permitted_types: NodeList,
}

impl Node for ClassOrInterfaceDeclaration {
	fn custom_initialization(&self) /* thrown(java.lang.IllegalArgumentException | java.lang.UnsupportedOperationException) */ {
		// The LPP crashes if the name or modifiers of a class don't have a range, but since the compact class name
		// is synthetic, this will always be the case for the implicit name and final modifier. There is already
		// a mechanism to handle this case in the LPP in the form of the `PHANTOM_KEY` data property. If this is
		// set to true for a given, the LPP does not attempt to find the range for this node.
		// To handle this for classes, an observer is created for all ClassOrInterfaceDeclarations to monitor
		// name/modifier changes along with the isCompact field and to set these as phantom or not when appropriate.
		// Another option would be to override the setName, setCompact etc. methods to include this functionality,
		// but a mechanism to stop the code generators from overwriting these methods would be necessary.
		self.register(Anon::new(), crate::com::github::javaparser::ast::node::ObserverRegistrationMode::JustThisNode)?;
		self.process_is_compact_change(&self.is_compact());
	}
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
		for i in 0..self.extended_types.size() {
			if self.extended_types.get(i) == node {
				self.extended_types.remove(i);
				return true;
			}
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.remove(i);
				return true;
			}
		}
		for i in 0..self.permitted_types.size() {
			if self.permitted_types.get(i) == node {
				self.permitted_types.remove(i);
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &Node, replacement_node: &Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.extended_types.size() {
			if self.extended_types.get(i) == node {
				self.extended_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.permitted_types.size() {
			if self.permitted_types.get(i) == node {
				self.permitted_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.set(i, replacement_node as TypeParameter)?;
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
		for i in 0..self.extended_types.size() {
			if self.extended_types.get(i) == node {
				self.extended_types.remove(i);
				return true;
			}
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.remove(i);
				return true;
			}
		}
		for i in 0..self.permitted_types.size() {
			if self.permitted_types.get(i) == node {
				self.permitted_types.remove(i);
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> ClassOrInterfaceDeclaration { self.accept(CloneVisitor::new(), null) as ClassOrInterfaceDeclaration }
	fn get_meta_model(&self) -> ClassOrInterfaceDeclarationMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::classOrInterfaceDeclarationMetaModel }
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
		for i in 0..self.extended_types.size() {
			if self.extended_types.get(i) == node {
				self.extended_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.permitted_types.size() {
			if self.permitted_types.get(i) == node {
				self.permitted_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.set(i, replacement_node as TypeParameter)?;
				return true;
			}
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

impl BodyDeclaration for ClassOrInterfaceDeclaration {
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
	fn is_callable_declaration(&self) -> bool { false }
	fn as_callable_declaration(&self) -> CallableDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CallableDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_class_or_interface_declaration(&self) -> bool { true }
	fn as_class_or_interface_declaration(&self) -> ClassOrInterfaceDeclaration { self }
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
	fn is_method_declaration(&self) -> bool { false }
	fn as_method_declaration(&self) -> MethodDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_type_declaration(&self) -> bool { true }
	fn as_type_declaration(&self) -> TypeDeclaration { self }
	fn if_annotation_declaration(&self, action: &Consumer) {}
	fn if_annotation_member_declaration(&self, action: &Consumer) {}
	fn if_callable_declaration(&self, action: &Consumer) {}
	fn if_class_or_interface_declaration(&self, action: &Consumer) { action.accept(self) }
	fn if_constructor_declaration(&self, action: &Consumer) {}
	fn if_enum_constant_declaration(&self, action: &Consumer) {}
	fn if_enum_declaration(&self, action: &Consumer) {}
	fn if_field_declaration(&self, action: &Consumer) {}
	fn if_initializer_declaration(&self, action: &Consumer) {}
	fn if_method_declaration(&self, action: &Consumer) {}
	fn if_type_declaration(&self, action: &Consumer) { action.accept(self) }
	fn if_record_declaration(&self, action: &Consumer) {}
	fn if_compact_constructor_declaration(&self, action: &Consumer) {}
	fn to_annotation_declaration(&self) -> Optional { Optional::empty() }
	fn to_annotation_member_declaration(&self) -> Optional { Optional::empty() }
	fn to_callable_declaration(&self) -> Optional { Optional::empty() }
	fn to_class_or_interface_declaration(&self) -> Optional { Optional::of(self) }
	fn to_constructor_declaration(&self) -> Optional { Optional::empty() }
	fn to_enum_constant_declaration(&self) -> Optional { Optional::empty() }
	fn to_enum_declaration(&self) -> Optional { Optional::empty() }
	fn to_field_declaration(&self) -> Optional { Optional::empty() }
	fn to_initializer_declaration(&self) -> Optional { Optional::empty() }
	fn to_method_declaration(&self) -> Optional { Optional::empty() }
	fn to_type_declaration(&self) -> Optional { Optional::of(self) }
	fn is_record_declaration(&self) -> bool { false }
	fn as_record_declaration(&self) -> RecordDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not RecordDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_record_declaration(&self) -> Optional { Optional::empty() }
	fn to_compact_constructor_declaration(&self) -> Optional { Optional::empty() }
}

impl TypeDeclaration for ClassOrInterfaceDeclaration {
	/// Adds the given declaration to the specified type.
	/// @param decl member declaration
	fn add_member(&self, decl: &BodyDeclaration) -> T {
		let members: NodeList<BodyDeclaration<?>> = self.get_members();
		members.add(decl);
		return self as T;
	}
	fn get_members(&self) -> NodeList { self.base.members }
	/// Return the modifiers of this type declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> NodeList { self.base.modifiers }
	fn set_members(&mut self, members: &NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(members)?;
		if members == self.base.members {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Members, self.base.members, members);
		if self.base.members != null {
			self.base.members.set_parent_node(null);
		}
		self.base.members = members;
		self.set_as_parent_node_of(members);
		return self as T;
	}
	fn set_modifiers(&mut self, modifiers: &NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(modifiers)?;
		if modifiers == self.base.modifiers {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Modifiers, self.base.modifiers, modifiers);
		if self.base.modifiers != null {
			self.base.modifiers.set_parent_node(null);
		}
		self.base.modifiers = modifiers;
		self.set_as_parent_node_of(modifiers);
		return self as T;
	}
	fn set_name(&mut self, name: &SimpleName) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(name)?;
		if name == self.base.name {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Name, self.base.name, name);
		if self.base.name != null {
			self.base.name.set_parent_node(null);
		}
		self.base.name = name;
		self.set_as_parent_node_of(name);
		return self as T;
	}
	fn get_name(&self) -> SimpleName { self.base.name }
	/// @return is this type's parent a CompilationUnit?
	fn is_top_level_type(&self) -> bool { self.get_parent_node().map(|p| java::lang::instance_of::<CompilationUnit>(p)).orElse(false) }
	/// @return methods or constructors whose signatures match the passed signature.
	fn get_callables_with_signature(&self, signature: &Signature) -> List { self.get_members().stream().filter(|m| java::lang::instance_of::<CallableDeclaration>(m)).map(|m| (m as CallableDeclaration<?>)).filter(|m| m.get_signature().equals(signature)).collect(&java::util::stream::Collectors::toList()) }
	fn get_fully_qualified_name(&self) -> Optional {
		if self.is_local_class_declaration() {
			return Optional::empty();
		}
		return self.base.get_fully_qualified_name();
	}
	/// @return is this type's parent a TypeDeclaration?
	/// NOTE: many people are confused over terminology. Refer to https://docs.oracle.com/javase/tutorial/java/javaOO/nested.html .
	fn is_nested_type(&self) -> bool { self.get_parent_node().map(|p| java::lang::instance_of::<TypeDeclaration>(p)).orElse(false) }
	fn resolve(&self) -> ResolvedReferenceTypeDeclaration { self.get_symbol_resolver().resolve_declaration(self, java::lang::class_of::<ResolvedReferenceTypeDeclaration>()) }
}

impl ClassOrInterfaceDeclaration for ClassOrInterfaceDeclaration {
	/// For LPP support, the name and modifiers of a compact class must be marked as phantom nodes. This is a
	/// convenience method that updates the PHANTOM_KEY for all relevant nodes when isCompact is changed.
	/// @param newIsCompact the new value of isCompact. Needed because observers are notified of the change
	/// before the value of the field is changed.
	fn process_is_compact_change(&self, new_is_compact: bool) {
		let name: SimpleName = self.get_name();
		if name != null {
			self.get_name().set_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY, new_is_compact);
		}
		let modifiers: NodeList<Modifier> = self.get_modifiers();
		if modifiers != null {
			self.get_modifiers().forEach(|modifier| {
				if modifier.get_keyword().equals(crate::com::github::javaparser::ast::modifier::Keyword::Final) {
					modifier.set_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY, new_is_compact);
				}
			});
		}
	}
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_extended_types(&self) -> NodeList { self.extended_types }
	fn get_implemented_types(&self) -> NodeList { self.implemented_types }
	fn get_permitted_types(&self) -> NodeList { self.permitted_types }
	fn get_type_parameters(&self) -> NodeList { self.type_parameters }
	fn is_interface(&self) -> bool { self.is_interface }
	fn set_extended_types(&mut self, extended_types: &NodeList) -> ClassOrInterfaceDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(extended_types)?;
		if extended_types == self.extendedTypes {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ExtendedTypes, self.extendedTypes, extended_types);
		if self.extendedTypes != null {
			self.extendedTypes.set_parent_node(null);
		}
		self.extendedTypes = extended_types;
		self.set_as_parent_node_of(extended_types);
		return self;
	}
	fn set_implemented_types(&mut self, implemented_types: &NodeList) -> ClassOrInterfaceDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(implemented_types)?;
		if implemented_types == self.implementedTypes {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ImplementedTypes, self.implementedTypes, implemented_types);
		if self.implementedTypes != null {
			self.implementedTypes.set_parent_node(null);
		}
		self.implementedTypes = implemented_types;
		self.set_as_parent_node_of(implemented_types);
		return self;
	}
	fn set_permitted_types(&mut self, permitted_types: &NodeList) -> ClassOrInterfaceDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(permitted_types)?;
		if permitted_types == self.permittedTypes {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::PermittedTypes, self.permittedTypes, permitted_types);
		if self.permittedTypes != null {
			self.permittedTypes.set_parent_node(null);
		}
		self.permittedTypes = permitted_types;
		self.set_as_parent_node_of(permitted_types);
		return self;
	}
	fn set_interface(&mut self, is_interface: bool) -> ClassOrInterfaceDeclaration {
		if is_interface == self.isInterface {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Interface, self.isInterface, is_interface);
		self.isInterface = is_interface;
		return self;
	}
	fn set_type_parameters(&mut self, type_parameters: &NodeList) -> ClassOrInterfaceDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(type_parameters)?;
		if type_parameters == self.typeParameters {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::TypeParameters, self.typeParameters, type_parameters);
		if self.typeParameters != null {
			self.typeParameters.set_parent_node(null);
		}
		self.typeParameters = type_parameters;
		self.set_as_parent_node_of(type_parameters);
		return self;
	}
	/// @return is this class's parent a LocalClassDeclarationStmt ?
	fn is_local_class_declaration(&self) -> bool { self.get_parent_node().map(|p| java::lang::instance_of::<LocalClassDeclarationStmt>(p)).orElse(false) }
	/// @return is this an inner class?
	/// NOTE: many people are confused over terminology. Refer to https://docs.oracle.com/javase/tutorial/java/javaOO/nested.html .
	fn is_inner_class(&self) -> bool { self.is_nested_type() && !self.is_interface && !self.is_static() }
	fn is_compact(&self) -> bool { self.is_compact }
	fn set_compact(&mut self, is_compact: bool) -> ClassOrInterfaceDeclaration {
		if is_compact == self.isCompact {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Compact, self.isCompact, is_compact);
		self.isCompact = is_compact;
		return self;
	}
}

impl ClassOrInterfaceDeclaration {
	pub fn new() -> ClassOrInterfaceDeclaration {
		ClassOrInterfaceDeclaration::new(null, NodeList::new(), NodeList::new(), false, SimpleName::new(), NodeList::new(), NodeList::new(), NodeList::new(), NodeList::new(), NodeList::new())
	}

	pub fn new(modifiers: &NodeList, is_interface: bool, name: &String) -> ClassOrInterfaceDeclaration {
		ClassOrInterfaceDeclaration::new(null, modifiers, NodeList::new(), is_interface, SimpleName::new(name), NodeList::new(), NodeList::new(), NodeList::new(), NodeList::new(), NodeList::new())
	}

	pub fn new(modifiers: &NodeList, annotations: &NodeList, is_interface: bool, name: &SimpleName, type_parameters: &NodeList, extended_types: &NodeList, implemented_types: &NodeList, permitted_types: &NodeList, members: &NodeList, is_compact: bool) -> ClassOrInterfaceDeclaration {
		ClassOrInterfaceDeclaration::new(null, modifiers, annotations, is_interface, name, type_parameters, extended_types, implemented_types, permitted_types, members, is_compact)
	}

	pub fn new(modifiers: &NodeList, annotations: &NodeList, is_interface: bool, name: &SimpleName, type_parameters: &NodeList, extended_types: &NodeList, implemented_types: &NodeList, permitted_types: &NodeList, members: &NodeList) -> ClassOrInterfaceDeclaration {
		ClassOrInterfaceDeclaration::new(null, modifiers, annotations, is_interface, name, type_parameters, extended_types, implemented_types, permitted_types, members, false)
	}

	pub fn new(token_range: &TokenRange, modifiers: &NodeList, annotations: &NodeList, is_interface: bool, name: &SimpleName, type_parameters: &NodeList, extended_types: &NodeList, implemented_types: &NodeList, permitted_types: &NodeList, members: &NodeList, is_compact: bool) -> ClassOrInterfaceDeclaration {
		let mut self_ = ClassOrInterfaceDeclaration {
			base: TypeDeclaration::new(token_range, modifiers, annotations, name, members),
			is_interface: false,
			is_compact: false,
			type_parameters: null,
			extended_types: null,
			implemented_types: null,
			permitted_types: null,
		};

		self_.set_interface(is_interface);
		self_.set_type_parameters(type_parameters);
		self_.set_extended_types(extended_types);
		self_.set_implemented_types(implemented_types);
		self_.set_permitted_types(permitted_types);
		self_.set_compact(is_compact);
		self_.custom_initialization();
		self_
	}

	pub fn new(token_range: &TokenRange, modifiers: &NodeList, annotations: &NodeList, is_interface: bool, name: &SimpleName, type_parameters: &NodeList, extended_types: &NodeList, implemented_types: &NodeList, permitted_types: &NodeList, members: &NodeList) -> ClassOrInterfaceDeclaration {
		let mut self_ = ClassOrInterfaceDeclaration {
			base: TypeDeclaration::new(token_range, modifiers, annotations, name, members),
			is_interface: false,
			is_compact: false,
			type_parameters: null,
			extended_types: null,
			implemented_types: null,
			permitted_types: null,
		};

		self_.set_interface(is_interface);
		self_.set_type_parameters(type_parameters);
		self_.set_extended_types(extended_types);
		self_.set_implemented_types(implemented_types);
		self_.set_permitted_types(permitted_types);
		self_.custom_initialization();
		self_
	}
}

impl NodeWithImplements for ClassOrInterfaceDeclaration {}

impl NodeWithExtends for ClassOrInterfaceDeclaration {}

impl NodeWithTypeParameters for ClassOrInterfaceDeclaration {}

impl NodeWithAbstractModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for ClassOrInterfaceDeclaration {}

impl NodeWithFinalModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for ClassOrInterfaceDeclaration {}

impl Resolvable for ClassOrInterfaceDeclaration {}

impl Cloneable for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_javadoc::NodeWithJavadoc for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_access_modifiers::NodeWithAccessModifiers for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_public_modifier::NodeWithPublicModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_private_modifier::NodeWithPrivateModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_protected_modifier::NodeWithProtectedModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_static_modifier::NodeWithStaticModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_strictfp_modifier::NodeWithStrictfpModifier for ClassOrInterfaceDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for ClassOrInterfaceDeclaration {}

struct Anon;

impl Anon {
	pub fn property_change(&self, observed_node: &Node, property: &ObservableProperty, old_value: &Object, new_value: &Object) /* thrown(java.lang.IllegalStateException) */ {
		if !(java::lang::instance_of::<ClassOrInterfaceDeclaration>(observed_node)) {
			return Err(IllegalStateException::new("It should not be possible for a compact class observer to be added to anything other than a ClassOrInterfaceDeclaration"));
		}
		if property.equals(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Name) {
			// If the name of the class changes, mark it as a phantom node if the class is compact
			let new_name: SimpleName = new_value as SimpleName;
			new_name.set_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY, is_compact);
		} else if property.equals(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Modifiers) {
			// If modifiers change, mark them as phantom nodes if the class is compact
			let new_modifiers: NodeList<Modifier> = new_value as NodeList<Modifier>;
			new_modifiers.forEach(|modifier| {
				if modifier.get_keyword().equals(crate::com::github::javaparser::ast::modifier::Keyword::Final) {
					modifier.set_data(crate::com::github::javaparser::ast::node::PHANTOM_KEY, is_compact);
				}
			});
		} else if property.equals(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Compact) {
			// If a compact class is made non-compact or vice versa, handle it properly
			self.process_is_compact_change(new_value as bool);
		}
	}
}