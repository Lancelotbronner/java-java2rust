use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::all_fields_constructor::AllFieldsConstructor;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::node_types::node_with_statements::NodeWithStatements;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::derived_property::DerivedProperty;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::metamodel::switch_entry_meta_model::SwitchEntryMetaModel;
use java::util::Optional;

/// <h1>One case in a switch statement</h1>
/// The main Javadoc is in {@link SwitchStmt}
/// <h2>Java 1.0-11</h2>
/// <pre>{@code
/// switch (i) {
/// case 1:
/// case 2:
/// System.out.println(444);
/// break;
/// default:
/// System.out.println(0);
/// }
/// }</pre>
/// <br>
/// This contains three SwitchEntrys. All of them are of type STATEMENT_GROUP.
/// <ul>
/// <li>The first one has label 1 and no statements.</li>
/// <li>The second has label 2 and two statements (the println and the break).</li>
/// <li>The third, the default, has no label and one statement.</li>
/// </ul>
/// <h2>Java 12-</h2>
/// <pre>{@code
/// case 1 -> 15*15;
/// case 2 -> { a++; b++; }
/// case 3 -> throw new Exception();
/// }</pre>
/// These are three new variants.
/// <ul>
/// <li>The first one is of type EXPRESSION and stores its {@link Expression} in an {@link ExpressionStmt} which is stored as the first and only statement in statements.</li>
/// <li>The second one is of type BLOCK and stores its {@link BlockStmt} as the first and only statement in statements.</li>
/// <li>The third one is of type THROWS_STATEMENT and stores its {@link ThrowStmt} as the first and only statement in statements.</li>
/// </ul>
/// <pre>{@code
/// case MONDAY, FRIDAY, SUNDAY -> 6;
/// }</pre>
/// Multiple case labels are now allowed.
/// <pre>{@code
/// case 16*16, 10+10 -> 6;
/// }</pre>
/// Many kinds of expressions are now allowed.
/// Note (https://github.com/javaparser/javaparser/pull/4679):
/// The JavaParser representation for SwitchEntry is (slightly) incorrect.
/// JP Assumes that the body of a SwitchEntry will be a list of statements which was true before switch expressions were added, but is no longer the case for this rule.
/// The workaround for this was to wrap the expression in an ExpressionStmt node which works well, but is not entirely correct according to the JLS since the ExpressionStmt in this specific case can contain any expression,
/// not just those which are legal expression statements according to the JLS, for example below (a lambda is not a valid expression statement, but the below snippet is still legal Java code):
/// <pre>{@code
/// return switch (o) {
/// case String s -> (arg) -> System.out.println(arg + s);
/// case null, default -> (arg) -> {};
/// };
/// }</pre>
/// https://docs.oracle.com/javase/specs/jls/se21/html/jls-15.html#jls-15.28
/// https://docs.oracle.com/javase/specs/jls/se21/html/jls-14.html#jls-14.8
/// @author Julio Vilmar Gesser
/// @see SwitchStmt
/// @see com.github.javaparser.ast.expr.SwitchExpr
pub trait SwitchEntry: crate::com::github::javaparser::ast::node::Node {
	/// This is required for the ConcreteSyntaxModel, specifically to determine whether this
	/// entry uses the classic switch statement syntax (e.g. `case X: ...`) or the newer
	/// switch expression syntax (`case X -> ...`).
	/// The entry type is STATEMENT_GROUP in the switch statement case and all other values
	/// are for the various switch expressions.
	fn is_switch_statement_entry(&self) -> bool;
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn get_labels(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn get_statements(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Sets the label
	/// @param labels the label, can be null
	/// @return this, the SwitchEntry
	fn set_labels(&mut self, labels: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
	fn set_statements(&mut self, statements: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
	fn get_type(&self) -> crate::com::github::javaparser::ast::stmt::switch_entry::Type;
	fn set_type(&mut self, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
	fn is_default(&self) -> bool;
	fn set_default(&mut self, is_default: bool) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
	fn get_guard(&self) -> java::util::Optional;
	fn set_guard(&mut self, guard: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
	fn remove_guard(&mut self) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
}

pub struct SwitchEntry {
	base: crate::com::github::javaparser::ast::node::Node,
	labels: crate::com::github::javaparser::ast::node_list::NodeList,
	statements: crate::com::github::javaparser::ast::node_list::NodeList,
	r#type: crate::com::github::javaparser::ast::stmt::switch_entry::Type,
	is_default: bool,
	guard: crate::com::github::javaparser::ast::expr::expression::Expression,
}

impl crate::com::github::javaparser::ast::node::Node for SwitchEntry {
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
	fn get_comment(&self) -> java::util::Optional { Optional::ofNullable(self.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.token_range) }
	fn set_token_range(&mut self, token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
		self.base.tokenRange = token_range;
		if token_range == null || !(token_range.get_begin().has_range() && token_range.get_end().has_range()) {
			self.base.range = null;
		} else {
			self.base.range = Range::new(token_range.get_begin().get_range().get().begin, token_range.get_end().get_range().get().end);
		}
		return self;
	}
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.range, range);
		self.base.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.comment == comment {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, self.base.comment, comment);
		if self.base.comment != null {
			self.base.comment.set_commented_node(null)?;
		}
		self.base.comment = comment;
		if comment != null {
			self.base.comment.set_commented_node(self)?;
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
	fn get_parent_node(&self) -> java::util::Optional { Optional::ofNullable(self.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		let removed: bool = self.base.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, comment, null);
			comment.set_parent_node(null);
			self.base.orphan_comments.trimToSize();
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
	fn get_orphan_comments(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> java::util::List {
		let comments: List = LinkedList::new(self.base.orphan_comments);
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
		if new_parent_node == self.base.parent_node {
			return self;
		}
		self.base.observers.forEach(|o| o.parent_change(self, self.base.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.base.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList = self.base.parent_node.childNodes;
			for i in 0..parent_child_nodes.size() {
				if parent_child_nodes.get(i) == self {
					parent_child_nodes.remove(i);
				}
			}
			parent_child_nodes.trimToSize();
		}
		self.base.parent_node = new_parent_node;
		// add to new parent, if any
		if self.base.parent_node != null {
			self.base.parent_node.childNodes.add(self);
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
		if self.base.data == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		let value: M = self.base.data.get(key) as M;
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
		if self.base.data == null {
			return java::util::Collections::emptySet();
		}
		return self.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &crate::com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.base.data == null {
			self.base.data = IdentityHashMap::new();
		}
		self.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.base.data == null {
			return false;
		}
		return self.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) {
		if self.base.data != null {
			self.base.data.remove(key);
		}
	}
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.guard != null {
			if node == self.guard {
				self.remove_guard();
				return true;
			}
		}
		for i in 0..self.labels.size() {
			if self.labels.get(i) == node {
				self.labels.remove(i);
				return true;
			}
		}
		for i in 0..self.statements.size() {
			if self.statements.get(i) == node {
				self.statements.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.guard != null {
			if node == self.guard {
				self.set_guard(replacement_node as Expression);
				return true;
			}
		}
		for i in 0..self.labels.size() {
			if self.labels.get(i) == node {
				self.labels.set(i, replacement_node as Expression)?;
				return true;
			}
		}
		for i in 0..self.statements.size() {
			if self.statements.get(i) == node {
				self.statements.set(i, replacement_node as Statement)?;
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
	fn notify_property_change<P>(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: P, new_value: P) { self.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.base.observers.remove(observer);
		self.base.observers.trimToSize();
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.observers.contains(observer) {
			self.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.observers.contains(observer) {
			self.base.observers.add(observer);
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
	fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool { self.base.observers.contains(observer) }
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.guard != null {
			if node == self.guard {
				self.remove_guard();
				return true;
			}
		}
		for i in 0..self.labels.size() {
			if self.labels.get(i) == node {
				self.labels.remove(i);
				return true;
			}
		}
		for i in 0..self.statements.size() {
			if self.statements.get(i) == node {
				self.statements.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry { self.accept(CloneVisitor::new(), null) as SwitchEntry }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::switch_entry_meta_model::SwitchEntryMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::switchEntryMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness { self.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.base.parsed = parsed;
		return self;
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.guard != null {
			if node == self.guard {
				self.set_guard(replacement_node as Expression);
				return true;
			}
		}
		for i in 0..self.labels.size() {
			if self.labels.get(i) == node {
				self.labels.set(i, replacement_node as Expression)?;
				return true;
			}
		}
		for i in 0..self.statements.size() {
			if self.statements.get(i) == node {
				self.statements.set(i, replacement_node as Statement)?;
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

impl crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry for SwitchEntry {
	/// This is required for the ConcreteSyntaxModel, specifically to determine whether this
	/// entry uses the classic switch statement syntax (e.g. `case X: ...`) or the newer
	/// switch expression syntax (`case X -> ...`).
	/// The entry type is STATEMENT_GROUP in the switch statement case and all other values
	/// are for the various switch expressions.
	fn is_switch_statement_entry(&self) -> bool { self.r#type == crate::com::github::javaparser::ast::stmt::switch_entry::Type::StatementGroup }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_labels(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.labels }
	fn get_statements(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.statements }
	/// Sets the label
	/// @param labels the label, can be null
	/// @return this, the SwitchEntry
	fn set_labels(&mut self, labels: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(labels)?;
		if labels == self.labels {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Labels, self.labels, labels);
		if self.labels != null {
			self.labels.set_parent_node(null);
		}
		self.labels = labels;
		self.set_as_parent_node_of(labels);
		return self;
	}
	fn set_statements(&mut self, statements: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(statements)?;
		if statements == self.statements {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Statements, self.statements, statements);
		if self.statements != null {
			self.statements.set_parent_node(null);
		}
		self.statements = statements;
		self.set_as_parent_node_of(statements);
		return self;
	}
	fn get_type(&self) -> crate::com::github::javaparser::ast::stmt::switch_entry::Type { self.r#type }
	fn set_type(&mut self, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(r#type)?;
		if r#type == self.type {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Type, self.type, r#type);
		self.type = r#type;
		return self;
	}
	fn is_default(&self) -> bool { self.is_default }
	fn set_default(&mut self, is_default: bool) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		if is_default == self.isDefault {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Default, self.isDefault, is_default);
		self.isDefault = is_default;
		return self;
	}
	fn get_guard(&self) -> java::util::Optional { Optional::ofNullable(self.guard) }
	fn set_guard(&mut self, guard: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		if guard == self.guard {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Guard, self.guard, guard);
		if self.guard != null {
			self.guard.set_parent_node(null);
		}
		self.guard = guard;
		self.set_as_parent_node_of(guard);
		return self;
	}
	fn remove_guard(&mut self) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry { self.set_guard(null as Expression) }
}

impl SwitchEntry {
	pub fn new() -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut self_ = SwitchEntry::new(null, NodeList<Expression>::new(), crate::com::github::javaparser::ast::stmt::switch_entry::Type::StatementGroup, NodeList::new(), false, null);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, labels: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type, statements: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut self_ = SwitchEntry::new(token_range, labels, r#type, statements, false, null);
		self_
	}

	pub fn new(labels: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type, statements: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut self_ = SwitchEntry::new(null, labels, r#type, statements, false, null);
		self_
	}

	pub fn new(labels: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type, statements: &crate::com::github::javaparser::ast::node_list::NodeList, is_default: bool, guard: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut self_ = SwitchEntry::new(null, labels, r#type, statements, is_default, guard);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, labels: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type, statements: &crate::com::github::javaparser::ast::node_list::NodeList, is_default: bool, guard: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut self_ = SwitchEntry {
			base: Node::new(token_range),
			labels: null,
			statements: null,
			r#type: null,
			is_default: false,
			guard: null,
		};

		self_.set_labels(labels);
		self_.set_type(r#type);
		self_.set_statements(statements);
		self_.set_default(is_default);
		self_.set_guard(guard);
		self_.custom_initialization();
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, labels: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::stmt::switch_entry::Type, statements: &crate::com::github::javaparser::ast::node_list::NodeList, is_default: bool) /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut self_ = SwitchEntry {
			base: Node::new(token_range),
			labels: null,
			statements: null,
			r#type: null,
			is_default: false,
			guard: null,
		};

		self_.set_labels(labels)?;
		self_.set_type(r#type)?;
		self_.set_statements(statements)?;
		self_.set_default(is_default);
		self_.custom_initialization();
		self_
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_statements::NodeWithStatements for SwitchEntry {}

impl java::lang::Cloneable for SwitchEntry {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for SwitchEntry {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for SwitchEntry {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for SwitchEntry {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for SwitchEntry {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for SwitchEntry {}

pub enum Type {
	StatementGroup,
	Expression,
	Block,
	ThrowsStatement
}