use crate::com::github::javaparser::java_token::Kind::EOF;
use crate::com::github::javaparser::providers::Providers::UTF8;
use crate::com::github::javaparser::providers::Providers::provider;
use crate::com::github::javaparser::range::Range::range;
use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseName;
use crate::com::github::javaparser::ast::modifier::Modifier::createModifierList;
use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::subtractPaths;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use crate::com::github::javaparser::ast::node_types::node_with_name::NodeWithName;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::compilation_unit_meta_model::CompilationUnitMetaModel;
use crate::com::github::javaparser::metamodel::internal_property::InternalProperty;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::printer::configurable_printer::ConfigurablePrinter;
use crate::com::github::javaparser::printer::printer::Printer;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use crate::com::github::javaparser::utils::class_utils::ClassUtils;
use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils;
use crate::com::github::javaparser::utils::utils::Utils;
use java::io::IOException;
use java::nio::charset::Charset;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util::List;
use java::util::Objects;
use java::util::Optional;
use java::util::function::Function;
use java::util::stream::Collectors;

/// <p>
/// This class represents the entire compilation unit. Each java file denotes a
/// compilation unit.
/// </p>
/// A compilation unit start with an optional package declaration,
/// followed by zero or more import declarations,
/// followed by zero or more type declarations.
/// @author Julio Vilmar Gesser
/// @see PackageDeclaration
/// @see ImportDeclaration
/// @see TypeDeclaration
/// @see Storage
pub trait CompilationUnit: crate::com::github::javaparser::ast::node::Node {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	/// Declare a specific printer
	fn printer(&mut self, printer: &crate::com::github::javaparser::printer::printer::Printer) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// @deprecated getComments was a too generic name and it could be confused with getComment
	/// or getAllContainedComments
	/// Use {@link #getAllComments()} instead
	fn get_comments(&self) -> java::util::List;
	/// Return a list containing all comments declared in this compilation unit.
	/// Including javadocs, line comments and block comments of all types,
	/// inner-classes and other members.<br>
	/// If there is no comment, an empty list is returned.
	/// @return list with all comments of this compilation unit.
	/// @see TraditionalJavadocComment
	/// @see com.github.javaparser.ast.comments.LineComment
	/// @see com.github.javaparser.ast.comments.BlockComment
	fn get_all_comments(&self) -> java::util::List;
	/// Retrieves the list of imports declared in this compilation unit or
	/// {@code null} if there is no import.
	/// @return the list of imports or {@code none} if there is no import
	fn get_imports(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn get_import(&self, i: i32) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
	/// Retrieves the package declaration of this compilation unit.<br>
	/// If this compilation unit has no package declaration (default package),
	/// {@code Optional.none()} is returned.
	/// @return the package declaration or {@code none}
	fn get_package_declaration(&self) -> java::util::Optional;
	/// Return the list of top level types declared in this compilation unit.<br>
	/// If there are no types declared, {@code none} is returned.
	/// @return the list of types or {@code none} null if there is no type
	/// @see AnnotationDeclaration
	/// @see ClassOrInterfaceDeclaration
	/// @see EnumDeclaration
	fn get_types(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Convenience method that wraps {@code getTypes()}.<br>
	/// If {@code i} is out of bounds, throws <code>IndexOutOfBoundsException.</code>
	/// @param i the index of the type declaration to retrieve
	fn get_type(&self, i: i32) -> crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
	/// Sets the list of imports of this compilation unit. The list is initially
	/// {@code null}.
	/// @param imports the list of imports
	fn set_imports(&mut self, imports: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	fn set_import(&self, i: i32, imports: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// adds an import if not implicitly imported by java (i.e. java.lang) or
	/// added before. Asterisk imports overrule the other imports within the same package.
	/// @param importDeclaration
	/// @return {@code this}
	fn add_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// @param importDeclaration
	/// @return {@code true}, if the import is implicit
	fn is_implicit_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> bool;
	/// Sets or clear the package declarations of this compilation unit.
	/// @param packageDeclaration the packageDeclaration declaration to set or {@code null} to default package
	fn set_package_declaration(&mut self, package_declaration: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Sets the list of types declared in this compilation unit.
	fn set_types(&mut self, types: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	fn set_type(&self, i: i32, r#type: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	fn add_type(&self, r#type: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// sets the package declaration of this compilation unit
	/// @param name the name of the package
	/// @return this, the {@link CompilationUnit}
	fn set_package_declaration(&mut self, name: &java::lang::String) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Add an import to the list of {@link ImportDeclaration} of this compilation unit<br>
	/// shorthand for {@link #addImport(String, boolean, boolean, boolean)} with name,false,false,false
	/// @param name the import name
	/// @return this, the {@link CompilationUnit}
	fn add_import(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Add an import to the list of {@link ImportDeclaration} of this compilation unit<br>
	/// shorthand for {@link #addImport(String)} with clazz.getName()
	/// @param clazz the class to import
	/// @return this, the {@link CompilationUnit}
	/// @throws IllegalArgumentException if clazz is an anonymous or local class
	fn add_import(&self, clazz: &java::lang::Class) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Add a non-module import to the list of {@link ImportDeclaration} of this compilation unit<br>
	/// <b>This method check if no import with the same name is already in the list</b>
	/// @param name the import name
	/// @param isStatic is it an "import static"
	/// @param isAsterisk does the import end with ".*"
	/// @return this, the {@link CompilationUnit}
	fn add_import(&self, name: &java::lang::String, is_static: bool, is_asterisk: bool) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Add an import to the list of {@link ImportDeclaration} of this compilation unit<br>
	/// <b>This method check if no import with the same name is already in the list</b>
	/// @param name the import name
	/// @param isStatic is it an "import static"
	/// @param isAsterisk does the import end with ".*"
	/// @param isModule is it an "import module"
	/// @return this, the {@link CompilationUnit}
	fn add_import(&self, name: &java::lang::String, is_static: bool, is_asterisk: bool, is_module: bool) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Add a public class to the types of this compilation unit
	/// @param name the class name
	/// @return the newly created class
	fn add_class(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	/// Add a class to the types of this compilation unit
	/// @param name the class name
	/// @param modifiers the modifiers (like Modifier.PUBLIC)
	/// @return the newly created class
	fn add_class(&self, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	/// Add a public interface class to the types of this compilation unit
	/// @param name the interface name
	/// @return the newly created class
	fn add_interface(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	/// Add an interface to the types of this compilation unit
	/// @param name the interface name
	/// @param modifiers the modifiers (like Modifier.PUBLIC)
	/// @return the newly created class
	fn add_interface(&self, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	/// Add a public enum to the types of this compilation unit
	/// @param name the enum name
	/// @return the newly created class
	fn add_enum(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
	/// Add an enum to the types of this compilation unit
	/// @param name the enum name
	/// @param modifiers the modifiers (like Modifier.PUBLIC)
	/// @return the newly created class
	fn add_enum(&self, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
	/// Add a public annotation declaration to the types of this compilation unit
	/// @param name the annotation name
	/// @return the newly created class
	fn add_annotation_declaration(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
	/// Add an annotation declaration to the types of this compilation unit
	/// @param name the annotation name
	/// @param modifiers the modifiers (like Modifier.PUBLIC)
	/// @return the newly created class
	fn add_annotation_declaration(&self, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
	/// Try to get a top level class declaration by its name
	/// @param className the class name (case-sensitive)
	fn get_class_by_name(&self, class_name: &java::lang::String) -> java::util::Optional;
	/// Try to get all local class declarations ending by its name (top level or inner class)
	/// @param className the class name (case-sensitive)
	fn get_local_declaration_from_classname(&self, class_name: &java::lang::String) -> java::util::List;
	/// Try to get a top level interface declaration by its name
	/// @param interfaceName the interface name (case-sensitive)
	fn get_interface_by_name(&self, interface_name: &java::lang::String) -> java::util::Optional;
	/// Try to get a top level enum declaration by its name
	/// @param enumName the enum name (case-sensitive)
	fn get_enum_by_name(&self, enum_name: &java::lang::String) -> java::util::Optional;
	/// @return the name that the primary type in this file should have, according to the filename in {@link Storage#getFileName()}.
	/// Empty if no file information is present (when this compilation unit wasn't parsed from a file.)
	fn get_primary_type_name(&self) -> java::util::Optional;
	/// @return the type whose name corresponds to the file name.
	/// Empty if no file information is present (when this compilation unit wasn't parsed from a file.)
	/// If for some strange reason there are multiple types of this name, the first one is returned.
	fn get_primary_type(&self) -> java::util::Optional;
	/// Try to get a top level annotation type declaration by its name
	/// @param annotationName the annotation name (case-sensitive)
	fn get_annotation_declaration_by_name(&self, annotation_name: &java::lang::String) -> java::util::Optional;
	/// Try to get a top level record declaration by its name
	/// @param recordName the enum name (case-sensitive)
	fn get_record_by_name(&self, record_name: &java::lang::String) -> java::util::Optional;
	fn remove_package_declaration(&mut self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// @return the module declared in this compilation unit.
	fn get_module(&self) -> java::util::Optional;
	fn set_module(&mut self, module: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	fn remove_module(&mut self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// @return information about where this compilation unit was loaded from, or empty if it wasn't loaded from a file.
	fn get_storage(&self) -> java::util::Optional;
	fn set_storage(&mut self, path: &java::nio::file::Path) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	fn set_storage(&mut self, path: &java::nio::file::Path, charset: &java::nio::charset::Charset) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Create (or overwrite) a module declaration in this compilation unit with name "name".
	/// @return the module
	fn set_module(&mut self, name: &java::lang::String) -> crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
	/// Recalculates the ranges of all nodes by looking at the sizes of the tokens.
	/// This is useful when you have manually inserted or deleted tokens and still want to use the ranges.
	fn recalculate_positions(&self) /* thrown(java.lang.IllegalStateException) */;
}

pub struct CompilationUnit {
	base: crate::com::github::javaparser::ast::node::Node,
	package_declaration: crate::com::github::javaparser::ast::package_declaration::PackageDeclaration,
	imports: crate::com::github::javaparser::ast::node_list::NodeList,
	types: crate::com::github::javaparser::ast::node_list::NodeList,
	module: crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration,
	storage: crate::com::github::javaparser::ast::compilation_unit::Storage,
}

impl crate::com::github::javaparser::ast::node::Node for CompilationUnit {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self) {}
	/*
	     * If there is no declared printer, returns a new default printer else returns a new printer with the current configuration
	     */
	fn get_printer(&mut self) -> crate::com::github::javaparser::printer::printer::Printer {
		if !self.contains_data(crate::com::github::javaparser::ast::node::PRINTER_KEY) {
			// create a default printer
			let printer: Printer = self.create_default_printer();
			self.printer(printer);
		}
		return self.get_data(crate::com::github::javaparser::ast::node::PRINTER_KEY)?;
	}
	/*
	     * If there is no declared printer, returns a new default printer else returns a new printer with the current configuration
	     */
	fn get_printer(&mut self) -> crate::com::github::javaparser::printer::printer::Printer {
		if !self.contains_data(crate::com::github::javaparser::ast::node::PRINTER_KEY) {
			// create a default printer
			let printer: Printer = self.create_default_printer();
			self.printer(printer);
		}
		return self.get_data(crate::com::github::javaparser::ast::node::PRINTER_KEY)?;
	}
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
		for i in 0..self.imports.size() {
			if self.imports.get(i) == node {
				self.imports.remove(i);
				return true;
			}
		}
		if self.module != null {
			if node == self.module {
				self.remove_module();
				return true;
			}
		}
		if self.package_declaration != null {
			if node == self.package_declaration {
				self.remove_package_declaration();
				return true;
			}
		}
		for i in 0..self.types.size() {
			if self.types.get(i) == node {
				self.types.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.imports.size() {
			if self.imports.get(i) == node {
				self.imports.set(i, replacement_node as ImportDeclaration)?;
				return true;
			}
		}
		if self.module != null {
			if node == self.module {
				self.set_module(replacement_node as ModuleDeclaration);
				return true;
			}
		}
		if self.package_declaration != null {
			if node == self.package_declaration {
				self.set_package_declaration(replacement_node as PackageDeclaration);
				return true;
			}
		}
		for i in 0..self.types.size() {
			if self.types.get(i) == node {
				self.types.set(i, replacement_node as TypeDeclaration)?;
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
		for i in 0..self.imports.size() {
			if self.imports.get(i) == node {
				self.imports.remove(i);
				return true;
			}
		}
		if self.module != null {
			if node == self.module {
				self.remove_module();
				return true;
			}
		}
		if self.package_declaration != null {
			if node == self.package_declaration {
				self.remove_package_declaration();
				return true;
			}
		}
		for i in 0..self.types.size() {
			if self.types.get(i) == node {
				self.types.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit { self.accept(CloneVisitor::new(), null) as CompilationUnit }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::compilation_unit_meta_model::CompilationUnitMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::compilationUnitMetaModel }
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
		for i in 0..self.imports.size() {
			if self.imports.get(i) == node {
				self.imports.set(i, replacement_node as ImportDeclaration)?;
				return true;
			}
		}
		if self.module != null {
			if node == self.module {
				self.set_module(replacement_node as ModuleDeclaration);
				return true;
			}
		}
		if self.package_declaration != null {
			if node == self.package_declaration {
				self.set_package_declaration(replacement_node as PackageDeclaration);
				return true;
			}
		}
		for i in 0..self.types.size() {
			if self.types.get(i) == node {
				self.types.set(i, replacement_node as TypeDeclaration)?;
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

impl crate::com::github::javaparser::ast::compilation_unit::CompilationUnit for CompilationUnit {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	/// Declare a specific printer
	fn printer(&mut self, printer: &crate::com::github::javaparser::printer::printer::Printer) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		self.set_data(crate::com::github::javaparser::ast::node::PRINTER_KEY, printer);
		return self;
	}
	/// @deprecated getComments was a too generic name and it could be confused with getComment
	/// or getAllContainedComments
	/// Use {@link #getAllComments()} instead
	fn get_comments(&self) -> java::util::List {
		let comments: List = self.get_all_contained_comments();
		self.get_comment().ifPresent(comments::add);
		return comments;
	}
	/// Return a list containing all comments declared in this compilation unit.
	/// Including javadocs, line comments and block comments of all types,
	/// inner-classes and other members.<br>
	/// If there is no comment, an empty list is returned.
	/// @return list with all comments of this compilation unit.
	/// @see TraditionalJavadocComment
	/// @see com.github.javaparser.ast.comments.LineComment
	/// @see com.github.javaparser.ast.comments.BlockComment
	fn get_all_comments(&self) -> java::util::List {
		let comments: List = self.get_all_contained_comments();
		self.get_comment().ifPresent(comments::add);
		return comments;
	}
	/// Retrieves the list of imports declared in this compilation unit or
	/// {@code null} if there is no import.
	/// @return the list of imports or {@code none} if there is no import
	fn get_imports(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.imports }
	fn get_import(&self, i: i32) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration { self.get_imports().get(i) }
	/// Retrieves the package declaration of this compilation unit.<br>
	/// If this compilation unit has no package declaration (default package),
	/// {@code Optional.none()} is returned.
	/// @return the package declaration or {@code none}
	fn get_package_declaration(&self) -> java::util::Optional { Optional::ofNullable(self.package_declaration) }
	/// Return the list of top level types declared in this compilation unit.<br>
	/// If there are no types declared, {@code none} is returned.
	/// @return the list of types or {@code none} null if there is no type
	/// @see AnnotationDeclaration
	/// @see ClassOrInterfaceDeclaration
	/// @see EnumDeclaration
	fn get_types(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.types }
	/// Convenience method that wraps {@code getTypes()}.<br>
	/// If {@code i} is out of bounds, throws <code>IndexOutOfBoundsException.</code>
	/// @param i the index of the type declaration to retrieve
	fn get_type(&self, i: i32) -> crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration { self.get_types().get(i) }
	/// Sets the list of imports of this compilation unit. The list is initially
	/// {@code null}.
	/// @param imports the list of imports
	fn set_imports(&mut self, imports: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(imports)?;
		if imports == self.imports {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Imports, self.imports, imports);
		if self.imports != null {
			self.imports.set_parent_node(null);
		}
		self.imports = imports;
		self.set_as_parent_node_of(imports);
		return self;
	}
	fn set_import(&self, i: i32, imports: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		self.get_imports().set(i, imports)?;
		return self;
	}
	/// adds an import if not implicitly imported by java (i.e. java.lang) or
	/// added before. Asterisk imports overrule the other imports within the same package.
	/// @param importDeclaration
	/// @return {@code this}
	fn add_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if import_declaration.is_asterisk() {
			self.get_imports().removeIf(|im| Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)));
		}
		if !self.is_implicit_import(import_declaration) && self.get_imports().stream().noneMatch(|im| im.equals(import_declaration) || (im.is_asterisk() && Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)))) {
			self.get_imports().add(import_declaration);
		}
		return self;
	}
	/// @param importDeclaration
	/// @return {@code true}, if the import is implicit
	fn is_implicit_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> bool {
		let import_package_name: Optional = crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration);
		if import_package_name.isPresent() {
			if crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_name(crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::JAVA_LANG).equals(&import_package_name.get()) {
				// java.lang is implicitly imported
				return true;
			}
			if self.package_declaration != null {
				// the import is within the same package
				let current_package_name: Name = self.package_declaration.get_name();
				return current_package_name.equals(&import_package_name.get());
			}
			return false;
		}
		return true;
	}
	/// Sets or clear the package declarations of this compilation unit.
	/// @param packageDeclaration the packageDeclaration declaration to set or {@code null} to default package
	fn set_package_declaration(&mut self, package_declaration: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if package_declaration == self.packageDeclaration {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::PackageDeclaration, self.packageDeclaration, package_declaration);
		if self.packageDeclaration != null {
			self.packageDeclaration.set_parent_node(null);
		}
		self.packageDeclaration = package_declaration;
		self.set_as_parent_node_of(package_declaration);
		return self;
	}
	/// Sets the list of types declared in this compilation unit.
	fn set_types(&mut self, types: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(types)?;
		if types == self.types {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Types, self.types, types);
		if self.types != null {
			self.types.set_parent_node(null);
		}
		self.types = types;
		self.set_as_parent_node_of(types);
		return self;
	}
	fn set_type(&self, i: i32, r#type: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let copy: NodeList<TypeDeclaration<?>> = NodeList::new();
		copy.add_all(&self.get_types());
		self.get_types().set(i, r#type)?;
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Types, copy, self.types);
		return self;
	}
	fn add_type(&self, r#type: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let copy: NodeList<TypeDeclaration<?>> = NodeList::new();
		copy.add_all(&self.get_types());
		self.get_types().add(r#type);
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Types, copy, self.types);
		return self;
	}
	/// Sets or clear the package declarations of this compilation unit.
	/// @param packageDeclaration the packageDeclaration declaration to set or {@code null} to default package
	fn set_package_declaration(&mut self, package_declaration: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if package_declaration == self.packageDeclaration {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::PackageDeclaration, self.packageDeclaration, package_declaration);
		if self.packageDeclaration != null {
			self.packageDeclaration.set_parent_node(null);
		}
		self.packageDeclaration = package_declaration;
		self.set_as_parent_node_of(package_declaration);
		return self;
	}
	/// adds an import if not implicitly imported by java (i.e. java.lang) or
	/// added before. Asterisk imports overrule the other imports within the same package.
	/// @param importDeclaration
	/// @return {@code this}
	fn add_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if import_declaration.is_asterisk() {
			self.get_imports().removeIf(|im| Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)));
		}
		if !self.is_implicit_import(import_declaration) && self.get_imports().stream().noneMatch(|im| im.equals(import_declaration) || (im.is_asterisk() && Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)))) {
			self.get_imports().add(import_declaration);
		}
		return self;
	}
	/// adds an import if not implicitly imported by java (i.e. java.lang) or
	/// added before. Asterisk imports overrule the other imports within the same package.
	/// @param importDeclaration
	/// @return {@code this}
	fn add_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if import_declaration.is_asterisk() {
			self.get_imports().removeIf(|im| Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)));
		}
		if !self.is_implicit_import(import_declaration) && self.get_imports().stream().noneMatch(|im| im.equals(import_declaration) || (im.is_asterisk() && Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)))) {
			self.get_imports().add(import_declaration);
		}
		return self;
	}
	/// adds an import if not implicitly imported by java (i.e. java.lang) or
	/// added before. Asterisk imports overrule the other imports within the same package.
	/// @param importDeclaration
	/// @return {@code this}
	fn add_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if import_declaration.is_asterisk() {
			self.get_imports().removeIf(|im| Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)));
		}
		if !self.is_implicit_import(import_declaration) && self.get_imports().stream().noneMatch(|im| im.equals(import_declaration) || (im.is_asterisk() && Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)))) {
			self.get_imports().add(import_declaration);
		}
		return self;
	}
	/// adds an import if not implicitly imported by java (i.e. java.lang) or
	/// added before. Asterisk imports overrule the other imports within the same package.
	/// @param importDeclaration
	/// @return {@code this}
	fn add_import(&self, import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if import_declaration.is_asterisk() {
			self.get_imports().removeIf(|im| Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)));
		}
		if !self.is_implicit_import(import_declaration) && self.get_imports().stream().noneMatch(|im| im.equals(import_declaration) || (im.is_asterisk() && Objects::equals(&crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(im).get(), &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit::get_import_package_name(import_declaration).orElse(null)))) {
			self.get_imports().add(import_declaration);
		}
		return self;
	}
	/// Add a public class to the types of this compilation unit
	/// @param name the class name
	/// @return the newly created class
	fn add_class(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration { self.add_class(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public class to the types of this compilation unit
	/// @param name the class name
	/// @return the newly created class
	fn add_class(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration { self.add_class(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public interface class to the types of this compilation unit
	/// @param name the interface name
	/// @return the newly created class
	fn add_interface(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration { self.add_interface(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public interface class to the types of this compilation unit
	/// @param name the interface name
	/// @return the newly created class
	fn add_interface(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration { self.add_interface(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public enum to the types of this compilation unit
	/// @param name the enum name
	/// @return the newly created class
	fn add_enum(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration { self.add_enum(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public enum to the types of this compilation unit
	/// @param name the enum name
	/// @return the newly created class
	fn add_enum(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration { self.add_enum(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public annotation declaration to the types of this compilation unit
	/// @param name the annotation name
	/// @return the newly created class
	fn add_annotation_declaration(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration { self.add_annotation_declaration(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Add a public annotation declaration to the types of this compilation unit
	/// @param name the annotation name
	/// @return the newly created class
	fn add_annotation_declaration(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration { self.add_annotation_declaration(name, crate::com::github::javaparser::ast::modifier::Keyword::Public) }
	/// Try to get a top level class declaration by its name
	/// @param className the class name (case-sensitive)
	fn get_class_by_name(&self, class_name: &java::lang::String) -> java::util::Optional { self.get_types().stream().filter(|r#type| r#type.get_name_as_string().equals(class_name) && java::lang::instance_of::<ClassOrInterfaceDeclaration>(r#type) && !(r#type as ClassOrInterfaceDeclaration).is_interface()).findFirst().map(|t| t as ClassOrInterfaceDeclaration) }
	/// Try to get all local class declarations ending by its name (top level or inner class)
	/// @param className the class name (case-sensitive)
	fn get_local_declaration_from_classname(&self, class_name: &java::lang::String) -> java::util::List { self.find_all(java::lang::class_of::<ClassOrInterfaceDeclaration>()).stream().filter(|cid| cid.get_fully_qualified_name().get().endsWith(class_name)).collect(&Collectors::toList()) }
	/// Try to get a top level interface declaration by its name
	/// @param interfaceName the interface name (case-sensitive)
	fn get_interface_by_name(&self, interface_name: &java::lang::String) -> java::util::Optional { self.get_types().stream().filter(|r#type| r#type.get_name_as_string().equals(interface_name) && java::lang::instance_of::<ClassOrInterfaceDeclaration>(r#type) && (r#type as ClassOrInterfaceDeclaration).is_interface()).findFirst().map(|t| t as ClassOrInterfaceDeclaration) }
	/// Try to get a top level enum declaration by its name
	/// @param enumName the enum name (case-sensitive)
	fn get_enum_by_name(&self, enum_name: &java::lang::String) -> java::util::Optional { self.get_types().stream().filter(|r#type| r#type.get_name_as_string().equals(enum_name) && java::lang::instance_of::<EnumDeclaration>(r#type)).findFirst().map(|t| t as EnumDeclaration) }
	/// @return the name that the primary type in this file should have, according to the filename in {@link Storage#getFileName()}.
	/// Empty if no file information is present (when this compilation unit wasn't parsed from a file.)
	fn get_primary_type_name(&self) -> java::util::Optional { self.get_storage().map(Storage::getFileName).map(Utils::removeFileExtension) }
	/// @return the type whose name corresponds to the file name.
	/// Empty if no file information is present (when this compilation unit wasn't parsed from a file.)
	/// If for some strange reason there are multiple types of this name, the first one is returned.
	fn get_primary_type(&self) -> java::util::Optional { self.get_primary_type_name().flatMap(|name| self.get_types().stream().filter(|t| t.get_name_as_string().equals(name)).findFirst()) }
	/// Try to get a top level annotation type declaration by its name
	/// @param annotationName the annotation name (case-sensitive)
	fn get_annotation_declaration_by_name(&self, annotation_name: &java::lang::String) -> java::util::Optional { self.get_types().stream().filter(|r#type| r#type.get_name_as_string().equals(annotation_name) && java::lang::instance_of::<AnnotationDeclaration>(r#type)).findFirst().map(|t| t as AnnotationDeclaration) }
	/// Try to get a top level record declaration by its name
	/// @param recordName the enum name (case-sensitive)
	fn get_record_by_name(&self, record_name: &java::lang::String) -> java::util::Optional { self.get_types().stream().filter(|r#type| r#type.get_name_as_string().equals(record_name) && java::lang::instance_of::<RecordDeclaration>(r#type)).findFirst().map(|t| t as RecordDeclaration) }
	fn remove_package_declaration(&mut self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit { self.set_package_declaration(null as PackageDeclaration) }
	/// @return the module declared in this compilation unit.
	fn get_module(&self) -> java::util::Optional { Optional::ofNullable(self.module) }
	fn set_module(&mut self, module: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if module == self.module {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Module, self.module, module);
		if self.module != null {
			self.module.set_parent_node(null);
		}
		self.module = module;
		self.set_as_parent_node_of(module);
		return self;
	}
	fn remove_module(&mut self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit { self.set_module(null as ModuleDeclaration) }
	/// @return information about where this compilation unit was loaded from, or empty if it wasn't loaded from a file.
	fn get_storage(&self) -> java::util::Optional { Optional::ofNullable(self.storage) }
	fn set_storage(&mut self, path: &java::nio::file::Path) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		self.storage = Storage::new(self, path);
		return self;
	}
	fn set_storage(&mut self, path: &java::nio::file::Path) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		self.storage = Storage::new(self, path);
		return self;
	}
	fn set_module(&mut self, module: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		if module == self.module {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Module, self.module, module);
		if self.module != null {
			self.module.set_parent_node(null);
		}
		self.module = module;
		self.set_as_parent_node_of(module);
		return self;
	}
	/// Recalculates the ranges of all nodes by looking at the sizes of the tokens.
	/// This is useful when you have manually inserted or deleted tokens and still want to use the ranges.
	fn recalculate_positions(&self) /* thrown(java.lang.IllegalStateException) */ {
		if !self.get_token_range().isPresent() {
			return Err(IllegalStateException::new("Can't recalculate positions without tokens."));
		}
		let mut cursor: Position = crate::com::github::javaparser::position::HOME;
		for t in self.get_token_range().get() {
			let token_length: i32 = if t.get_kind() == Kind::Eof.get_kind() { 0 } else { t.get_text().length() - 1 };
			t.set_range(&crate::com::github::javaparser::range::Range::range(cursor, &cursor.right(token_length)));
			if t.get_category().is_end_of_line() {
				cursor = cursor.next_line();
			} else {
				cursor = cursor.right(token_length + 1);
			}
		}
	}
}

impl CompilationUnit {
	const JAVA_LANG: java::lang::String = "java.lang";

	pub fn new() -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let mut self_ = CompilationUnit::new(null, null, NodeList::new(), NodeList::new(), null);
		self_
	}

	pub fn new(package_declaration: &java::lang::String) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let mut self_ = CompilationUnit::new(null, PackageDeclaration::new(Name::new(package_declaration)), NodeList::new(), NodeList::new(), null);
		self_
	}

	pub fn new(package_declaration: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration, imports: &crate::com::github::javaparser::ast::node_list::NodeList, types: &crate::com::github::javaparser::ast::node_list::NodeList, module: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let mut self_ = CompilationUnit::new(null, package_declaration, imports, types, module);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, package_declaration: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration, imports: &crate::com::github::javaparser::ast::node_list::NodeList, types: &crate::com::github::javaparser::ast::node_list::NodeList, module: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let mut self_ = CompilationUnit {
			base: Node::new(token_range),
			package_declaration: null,
			imports: null,
			types: null,
			module: null,
			storage: null,
		};

		self_.set_package_declaration(package_declaration);
		self_.set_imports(imports);
		self_.set_types(types);
		self_.set_module(module);
		self_.custom_initialization();
		self_
	}

	fn get_import_package_name(import_declaration: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> java::util::Optional {
		return (if import_declaration.is_asterisk() { Name::new(&import_declaration.get_name(), "*") } else { import_declaration.get_name() }).get_qualifier();
	}
}

impl java::lang::Cloneable for CompilationUnit {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for CompilationUnit {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for CompilationUnit {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for CompilationUnit {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for CompilationUnit {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for CompilationUnit {}

/// Information about where this compilation unit was loaded from.
/// This class only stores the absolute location.
/// For more flexibility use SourceRoot.
pub struct Storage {
	compilation_unit: crate::com::github::javaparser::ast::compilation_unit::CompilationUnit,
	path: java::nio::file::Path,
	encoding: java::nio::charset::Charset,
}

impl Storage {
	fn new(compilation_unit: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, path: &java::nio::file::Path) -> crate::com::github::javaparser::ast::compilation_unit::Storage {
		let mut self_ = Storage::new(compilation_unit, path, crate::com::github::javaparser::providers::UTF8);
		self_
	}

	fn new(compilation_unit: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, path: &java::nio::file::Path, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::ast::compilation_unit::Storage {
		let mut self_ = Storage {
			compilation_unit: null,
			path: null,
			encoding: null,
		};

		self_.compilationUnit = compilation_unit;
		self_.path = path.toAbsolutePath();
		self_.encoding = encoding;
		self_
	}

	/// @return the path to the source for this CompilationUnit
	pub fn get_path(&self) -> java::nio::file::Path {
		return self.path;
	}

	/// @return the CompilationUnit this Storage is about.
	pub fn get_compilation_unit(&self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		return self.compilation_unit;
	}

	/// @return the encoding used to read the file.
	pub fn get_encoding(&self) -> java::nio::charset::Charset {
		return self.encoding;
	}

	/// @return the source root directory, calculated from the path of this compiation unit, and the package
	/// declaration of this compilation unit. If the package declaration is invalid (when it does not match the end
	/// of the path) a RuntimeException is thrown.
	pub fn get_source_root(&self) -> java::nio::file::Path {
		/* final */ let pkg_as_string: Optional = self.compilation_unit.get_package_declaration().map(NodeWithName::getNameAsString);
		return pkg_as_string.map(|p| Paths::get(&CodeGenerationUtils::package_to_path(p))).map(|pkg| crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::subtract_paths(&self.get_directory(), pkg)?).orElseGet(|| self.get_directory());
	}

	pub fn get_file_name(&self) -> java::lang::String {
		return self.path.getFileName().toString();
	}

	pub fn get_directory(&self) -> java::nio::file::Path {
		return self.path.getParent();
	}

	/// Saves the compilation unit to its original location
	pub fn save(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		self.save(|cu| self.compilation_unit.get_printer().print(cu));
	}

	/// Saves a compilation unit to its original location with formatting according to the function passed as a
	/// parameter.
	/// @param makeOutput a function that formats the compilation unit
	pub fn save(&self, make_output: &java::util::function::Function) /* thrown(java.lang.RuntimeException) */ {
		self.save(make_output, self.encoding)?;
	}

	/// Saves a compilation unit to its original location with formatting and encoding according to the function and
	/// encoding passed as a parameter.
	/// @param makeOutput a function that formats the compilation unit
	/// @param encoding the encoding to use for the saved file
	pub fn save(&self, make_output: &java::util::function::Function, encoding: &java::nio::charset::Charset) /* thrown(java.lang.RuntimeException) */ {
		let r0 = 'try0: {
			Files::createDirectories(&self.path.getParent());
			/* final */ let code: String = make_output.apply(&self.get_compilation_unit());
			Files::write(self.path, &code.getBytes(encoding));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	pub fn reparse(&self, java_parser: &crate::com::github::javaparser::java_parser::JavaParser) -> crate::com::github::javaparser::parse_result::ParseResult {
		let r0 = 'try0: {
			return java_parser.parse(ParseStart.COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(&self.get_path()));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return java_parser.parse(ParseStart.COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(&self.get_path()));
			}
		}
	}
}