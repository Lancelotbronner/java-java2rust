use crate::com::github::javaparser::ast::node::Parsedness::UNPARSABLE;
use crate::com::github::javaparser::utils::position_utils::PositionUtils::sortByBeginPosition;
use crate::com::github::javaparser::utils::utils::Utils::*;
use java::util::stream::Collectors::joining;
use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::comments;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules;
use crate::com::github::javaparser::ast::node_types::node_with_traversable_scope::NodeWithTraversableScope;
use crate::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::node_types::node_with_variables::NodeWithVariables;
use crate::com::github::javaparser::ast::node_types::switch_node::SwitchNode;
use crate::com::github::javaparser::ast::stmt;
use crate::com::github::javaparser::ast::r#type;
use crate::com::github::javaparser::ast::visitor::visitable::Visitable;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption;
use crate::com::github::javaparser::printer::configuration::default_configuration_option::DefaultConfigurationOption;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption;
use crate::com::github::javaparser::printer::configuration::import_ordering_strategy::ImportOrderingStrategy;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use crate::com::github::javaparser::printer::configuration::imports::default_import_ordering_strategy::DefaultImportOrderingStrategy;
use java::util;
use java::util::concurrent::atomic::AtomicBoolean;
use java::util::regex::Pattern;

/// Outputs the AST as formatted Java source code.
pub struct DefaultPrettyPrinterVisitor {
	configuration: crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration,
	printer: crate::com::github::javaparser::printer::source_printer::SourcePrinter,
}

impl DefaultPrettyPrinterVisitor {
	pub fn new(configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::default_pretty_printer_visitor::DefaultPrettyPrinterVisitor {
		let mut self_ = DefaultPrettyPrinterVisitor::new(configuration, SourcePrinter::new(configuration));
		self_
	}

	pub fn new(configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) -> crate::com::github::javaparser::printer::default_pretty_printer_visitor::DefaultPrettyPrinterVisitor {
		let mut self_ = DefaultPrettyPrinterVisitor {
			configuration: null,
			printer: null,
		};

		self_.configuration = configuration;
		self_.printer = printer;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.printer.to_string();
	}

	/// Print a list of modifiers on a declaration.
	/// By default, this simply outputs the string representations of the modifiers separated by spaces.
	fn print_modifiers(&mut self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) {
		if modifiers.size() > 0 {
			self.printer.print(modifiers.stream().map(Modifier::getKeyword).map(Keyword::asString).collect(&java::util::stream::Collectors::joining(" ")) + " ");
		}
	}

	/// Print a list of body declarations.
	/// By default, this outputs declarations surrounded with a newline before and after.
	fn print_members(&mut self, members: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) {
		for /* final */ member in members {
			self.printer.println();
			member.accept(self, arg);
			self.printer.println();
		}
	}

	/// Print a list of compact class members. This is similar to {@see printMembers} with the exception that the
	/// empty lines preceding the first member and following the last member are not printed.
	fn print_compact_class_members(&mut self, members: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) {
		let mut member: BodyDeclaration<?>;
		let size: i32 = members.size();
		for i in 0..size {
			member = members.get(i);
			if i > 0 {
				// Only print the preceding line if this is not the first member in the list
				self.printer.println();
			}
			member.accept(self, arg);
			if i < size - 1 {
				// Only print the following line if this is not the last member in the list
				self.printer.println();
			}
		}
	}

	/// Print a list of annotations on a member, i.e., a top-level or body declaration.
	/// By default, this outputs each annotation on a separate line.
	fn print_member_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) {
		if annotations.is_empty() {
			return;
		}
		for /* final */ a in annotations {
			a.accept(self, arg);
			self.printer.println();
		}
	}

	/// Prints a list of annotations.
	/// By default, outputs the {@code annotations} followed by spaces.
	/// If {@code prefixWithASpace} is set, outputs an additional space at the beginning if there are annotations
	/// to output.
	fn print_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, prefix_with_a_space: bool, arg: &java::lang::Void) {
		if annotations.is_empty() {
			return;
		}
		if prefix_with_a_space {
			self.printer.print(" ");
		}
		for annotation in annotations {
			annotation.accept(self, arg);
			self.printer.print(" ");
		}
	}

	/// Print type arguments.
	/// This outputs type arguments using the {@code <T1, ..., Tn>} syntax.
	fn print_type_args(&mut self, node_with_type_arguments: &crate::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments, arg: &java::lang::Void) {
		let type_arguments: NodeList<Type> = node_with_type_arguments.get_type_arguments().orElse(null);
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(type_arguments) {
			self.printer.print("<");
			{
				/* final */ let mut i: Iterator = type_arguments.iterator();
				while i.hasNext() {
					/* final */ let t: Type = i.next();
					t.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
			self.printer.print(">");
		}
	}

	/// Print type parameters.
	/// This outputs type parameters using the {@code <T1 [extends ...] [super...], ..., Tn>} syntax.
	fn print_type_parameters(&mut self, args: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) {
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			self.printer.print("<");
			{
				/* final */ let mut i: Iterator = args.iterator();
				while i.hasNext() {
					/* final */ let t: TypeParameter = i.next();
					t.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
			self.printer.print(">");
		}
	}

	/// Outputs arguments to a method/constructor call.
	/// This outputs arguments using the {@code (arg1, ..., argn)} syntax,
	/// using either one-line or multi-line argument lists.
	fn print_arguments<T>(&mut self, args: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) /* thrown(java.lang.IllegalStateException) */ {
		self.printer.print("(");
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			let column_align_parameters: bool = (args.size() > 1) && self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignParameters).isPresent();
			if column_align_parameters {
				self.printer.indent_with_align_to(self.printer.get_cursor().column);
			}
			{
				/* final */ let mut i: Iterator = args.iterator();
				while i.hasNext() {
					/* final */ let e: T = i.next();
					e.accept(self, arg);
					if i.hasNext() {
						self.printer.print(",");
						if column_align_parameters {
							self.printer.println();
						} else {
							self.printer.print(" ");
						}
					}
				}
			}
			if column_align_parameters {
				self.printer.unindent()?;
			}
		}
		self.printer.print(")");
	}

	/// General list output functionality - no output for empty lists.
	/// This outputs nothing if {@code args} is empty, and {@code prefix args[0] separator ... separator arg[n] suffix}
	/// otherwise.
	/// @param args the nodes to output
	/// @param arg ignored
	/// @param prefix prefix for the list output
	/// @param separator seperator between the list items
	/// @param postfix suffix for the list output
	fn print_pre_post_fix_optional_list(&mut self, args: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void, prefix: &java::lang::String, separator: &java::lang::String, postfix: &java::lang::String) {
		if !args.is_empty() {
			self.printer.print(prefix);
			{
				/* final */ let mut i: Iterator = args.iterator();
				while i.hasNext() {
					/* final */ let v: Visitable = i.next();
					v.accept(self, arg);
					if i.hasNext() {
						self.printer.print(separator);
					}
				}
			}
			self.printer.print(postfix);
		}
	}

	/// General list output functionality with output for empty lists.
	/// This outputs @{code prefix suffix} if {@code args} is empty, and {@code prefix args[0] separator ... separator arg[n] suffix}
	/// otherwise.
	/// @param args the nodes to output
	/// @param arg ignored
	/// @param prefix prefix for the list output
	/// @param separator seperator between the list items
	/// @param postfix suffix for the list output
	fn print_pre_post_fix_required_list(&mut self, args: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void, prefix: &java::lang::String, separator: &java::lang::String, postfix: &java::lang::String) {
		self.printer.print(prefix);
		if !args.is_empty() {
			{
				/* final */ let mut i: Iterator = args.iterator();
				while i.hasNext() {
					/* final */ let v: Visitable = i.next();
					v.accept(self, arg);
					if i.hasNext() {
						self.printer.print(separator);
					}
				}
			}
		}
		self.printer.print(postfix);
	}

	/// Output a comment, if any.
	fn print_comment(&self, comment: &java::util::Optional, arg: &java::lang::Void) {
		comment.ifPresent(|c| c.accept(self, arg));
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_parsed() == Parsedness::Unparsable {
			self.printer.println("???");
			return;
		}
		if n.get_package_declaration().isPresent() {
			n.get_package_declaration().get().accept(self, arg);
		}
		self.print_imports(&n.get_imports(), arg);
		{
			/* final */ let mut i: Iterator = n.get_types().iterator();
			while i.hasNext() {
				i.next().accept(self, arg);
				self.printer.println();
				if i.hasNext() {
					self.printer.println();
				}
			}
		}
		n.get_module().ifPresent(|m| m.accept(self, arg));
		self.print_orphan_comments_ending(n);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.printer.print("package ");
		n.get_name().accept(self, arg);
		self.printer.println(";");
		self.printer.println();
		self.print_orphan_comments_ending(n);
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name_expr::NameExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_name().accept(self, arg);
		self.print_orphan_comments_ending(n);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_qualifier().isPresent() {
			n.get_qualifier().get().accept(self, arg);
			self.printer.print(".");
		}
		self.printer.print(&n.get_identifier());
		self.print_orphan_comments_ending(n);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(&n.get_identifier());
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if !n.is_compact() {
			self.print_member_annotations(&n.get_annotations(), arg);
			self.print_modifiers(&n.get_modifiers());
			if n.is_interface() {
				self.printer.print("interface ");
			} else {
				self.printer.print("class ");
			}
			n.get_name().accept(self, arg);
			self.print_type_parameters(&n.get_type_parameters(), arg);
			if !n.get_extended_types().is_empty() {
				self.printer.print(" extends ");
				{
					/* final */ let mut i: Iterator = n.get_extended_types().iterator();
					while i.hasNext() {
						/* final */ let c: ClassOrInterfaceType = i.next();
						c.accept(self, arg);
						if i.hasNext() {
							self.printer.print(", ");
						}
					}
				}
			}
			if !n.get_implemented_types().is_empty() {
				self.printer.print(" implements ");
				{
					/* final */ let mut i: Iterator = n.get_implemented_types().iterator();
					while i.hasNext() {
						/* final */ let c: ClassOrInterfaceType = i.next();
						c.accept(self, arg);
						if i.hasNext() {
							self.printer.print(", ");
						}
					}
				}
			}
			if !n.get_permitted_types().is_empty() {
				self.printer.print(" permits ");
				{
					/* final */ let mut i: Iterator = n.get_permitted_types().iterator();
					while i.hasNext() {
						/* final */ let c: ClassOrInterfaceType = i.next();
						c.accept(self, arg);
						if i.hasNext() {
							self.printer.print(", ");
						}
					}
				}
			}
			self.printer.println(" {");
			self.printer.indent()?;
		}
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_members()) {
			if n.is_compact() {
				self.print_compact_class_members(&n.get_members(), arg);
			} else {
				self.print_members(&n.get_members(), arg);
			}
		}
		self.print_orphan_comments_ending(n);
		if !n.is_compact() {
			self.printer.unindent()?;
			self.printer.print("}");
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		self.printer.print("record ");
		n.get_name().accept(self, arg);
		self.print_type_parameters(&n.get_type_parameters(), arg);
		self.printer.print("(");
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_parameters()) {
			{
				/* final */ let mut i: Iterator = n.get_parameters().iterator();
				while i.hasNext() {
					/* final */ let p: Parameter = i.next();
					p.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(")");
		if !n.get_implemented_types().is_empty() {
			self.printer.print(" implements ");
			{
				/* final */ let mut i: Iterator = n.get_implemented_types().iterator();
				while i.hasNext() {
					/* final */ let c: ClassOrInterfaceType = i.next();
					c.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.println(" {");
		self.printer.indent()?;
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_members()) {
			self.print_members(&n.get_members(), arg);
		}
		self.print_orphan_comments_ending(n);
		self.printer.unindent()?;
		self.printer.print("}");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		if self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments).isPresent() && self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintJavadoc).isPresent() {
			self.printer.println(&n.get_header());
			/* final */ let comment_content: String = crate::com::github::javaparser::utils::utils::Utils::normalize_eol_in_text_block(&n.get_content(), &self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter).get().as_string());
			let lines: [String; _] = comment_content.split("\\R");
			let stripped_lines: List = ArrayList::new();
			for line in lines {
				/* final */ let trimmed_line: String = line.trim();
				if trimmed_line.startsWith("*") {
					line = trimmed_line.substring(1);
				}
				line = crate::com::github::javaparser::utils::utils::Utils::trim_trailing_spaces(line);
				stripped_lines.add(line);
			}
			let mut skipping_leading_empty_lines: bool = true;
			let mut prepend_empty_line: bool = false;
			let prepend_space: bool = stripped_lines.stream().anyMatch(|line| !line.isEmpty() && !line.startsWith(" "));
			for line in stripped_lines {
				if line.isEmpty() {
					if !skipping_leading_empty_lines {
						prepend_empty_line = true;
					}
				} else {
					skipping_leading_empty_lines = false;
					if prepend_empty_line {
						self.printer.println(" *");
						prepend_empty_line = false;
					}
					self.printer.print(" *");
					if prepend_space {
						self.printer.print(" ");
					}
					self.printer.println(line);
				}
			}
			self.printer.println(" " + n.get_footer());
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_scope().isPresent() {
			n.get_scope().get().accept(self, arg);
			self.printer.print(".");
		}
		self.print_annotations(&n.get_annotations(), false, arg);
		n.get_name().accept(self, arg);
		if n.is_using_diamond_operator() {
			self.printer.print("<>");
		} else {
			self.print_type_args(n, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		n.get_name().accept(self, arg);
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_type_bound()) {
			self.printer.print(" extends ");
			{
				/* final */ let mut i: Iterator = n.get_type_bound().iterator();
				while i.hasNext() {
					/* final */ let c: ClassOrInterfaceType = i.next();
					c.accept(self, arg);
					if i.hasNext() {
						self.printer.print(" & ");
					}
				}
			}
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), true, arg);
		self.printer.print(&n.get_type().as_string());
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::array_type::ArrayType, arg: &java::lang::Void) {
		/* final */ let array_type_buffer: List = LinkedList::new();
		let mut r#type: Type = n;
		while java::lang::instance_of::<ArrayType>(r#type) {
			/* final */ let array_type: ArrayType = r#type as ArrayType;
			array_type_buffer.add(array_type);
			r#type = array_type.get_component_type();
		}
		r#type.accept(self, arg);
		for array_type in array_type_buffer {
			self.print_annotations(&array_type.get_annotations(), true, arg);
			self.printer.print("[]");
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel, arg: &java::lang::Void) {
		self.print_annotations(&n.get_annotations(), true, arg);
		self.printer.print("[");
		if n.get_dimension().isPresent() {
			n.get_dimension().get().accept(self, arg);
		}
		self.printer.print("]");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		let mut is_first: bool = true;
		for element in n.get_elements() {
			if is_first {
				is_first = false;
			} else {
				self.printer.print(" & ");
			}
			element.accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::union_type::UnionType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), true, arg);
		let mut is_first: bool = true;
		for element in n.get_elements() {
			if is_first {
				is_first = false;
			} else {
				self.printer.print(" | ");
			}
			element.accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		self.printer.print("?");
		if n.get_extended_type().isPresent() {
			self.printer.print(" extends ");
			n.get_extended_type().get().accept(self, arg);
		}
		if n.get_super_type().isPresent() {
			self.printer.print(" super ");
			n.get_super_type().get().accept(self, arg);
		}
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::unknown_type::UnknownType, arg: &java::lang::Void) {// Nothing to print
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		if !n.get_variables().is_empty() {
			let maximum_common_type: Optional = n.get_maximum_common_type();
			maximum_common_type.ifPresent(|t| t.accept(self, arg));
			if !maximum_common_type.isPresent() {
				self.printer.print("???");
			}
		}
		self.printer.print(" ");
		{
			/* final */ let mut i: Iterator = n.get_variables().iterator();
			while i.hasNext() {
				/* final */ let var: VariableDeclarator = i.next();
				var.accept(self, arg);
				if i.hasNext() {
					self.printer.print(", ");
				}
			}
		}
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_name().accept(self, arg);
		n.find_ancestor(java::lang::class_of::<NodeWithVariables>()).if_present(|ancestor| (ancestor as NodeWithVariables<?>).get_maximum_common_type().ifPresent(|common_type| {
			/* final */ let r#type: Type = n.get_type();
			let mut array_type: ArrayType = null;
			for i in common_type.get_array_level()..r#type.get_array_level() {
				if array_type == null {
					array_type = r#type as ArrayType;
				} else {
					array_type = array_type.get_component_type() as ArrayType;
				}
				self.print_annotations(&array_type.get_annotations(), true, arg);
				self.printer.print("[]");
			}
		}));
		if n.get_initializer().isPresent() {
			self.printer.print(" = ");
			n.get_initializer().get().accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("{");
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_values()) {
			/* final */ let multi_line: bool = self.do_print_as_array_of_annotations(n);
			if multi_line {
				self.printer.println();
				self.printer.indent()?;
				self.printer.indent()?;
			} else {
				self.printer.print(" ");
			}
			{
				/* final */ let mut i: Iterator = n.get_values().iterator();
				while i.hasNext() {
					/* final */ let expr: Expression = i.next();
					expr.accept(self, arg);
					if i.hasNext() {
						self.printer.print(if multi_line { "," } else { ", " });
						if multi_line {
							self.printer.println();
						}
					}
				}
			}
			if multi_line {
				self.printer.println();
				self.printer.unindent()?;
				self.printer.unindent()?;
			} else {
				self.printer.print(" ");
			}
		}
		self.print_orphan_comments_ending(n);
		self.printer.print("}");
	}

	/// Should the given array initializer expression be output on multiple lines,
	/// as an array of annotations?
	/// @return true iff the {@code INDENT_PRINT_ARRAYS_OF_ANNOTATIONS} is set
	/// and the array consists of {@code AnnotationExpr} entries.
	fn do_print_as_array_of_annotations(&self, n: &crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr) -> bool {
		return self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentPrintArraysOfAnnotations).isPresent() && n.get_values().stream().allMatch(|s| java::lang::instance_of::<AnnotationExpr>(s));
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::void_type::VoidType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		self.printer.print("void");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::r#type::var_type::VarType, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		self.printer.print("var");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modifier::Modifier, arg: &java::lang::Void) {
		self.printer.print(&n.get_keyword().as_string());
		self.printer.print(" ");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("new ");
		n.get_element_type().accept(self, arg);
		for level in n.get_levels() {
			level.accept(self, arg);
		}
		if n.get_initializer().isPresent() {
			self.printer.print(" ");
			n.get_initializer().get().accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_target().accept(self, arg);
		if self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators).isPresent() {
			self.printer.print(" ");
		}
		self.printer.print(&n.get_operator().as_string());
		if self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators).isPresent() {
			self.printer.print(" ");
		}
		n.get_value().accept(self, arg);
	}

	/// work in progress for issue-545
	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_left().accept(self, arg);
		if self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators).isPresent() {
			self.printer.print(" ");
		}
		self.printer.print(&n.get_operator().as_string());
		if self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators).isPresent() {
			self.printer.print(" ");
		}
		n.get_right().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::cast_expr::CastExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("(");
		n.get_type().accept(self, arg);
		self.printer.print(") ");
		n.get_expression().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::class_expr::ClassExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_type().accept(self, arg);
		self.printer.print(".class");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_condition().accept(self, arg);
		self.printer.print(" ? ");
		n.get_then_expr().accept(self, arg);
		self.printer.print(" : ");
		n.get_else_expr().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("(");
		n.get_inner().accept(self, arg);
		self.printer.print(")");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_scope().accept(self, arg);
		self.printer.print(".");
		n.get_name().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_expression().accept(self, arg);
		self.printer.print(" instanceof ");
		if n.get_pattern().isPresent() {
			n.get_pattern().get().accept(self, arg);
		} else {
			n.get_type().accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, arg: &java::lang::Void) {
		self.print_modifiers(&n.get_modifiers());
		n.get_type().accept(self, arg);
		self.printer.print(" ");
		n.get_name().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_type().accept(self, arg);
		self.print_arguments(&n.get_pattern_list(), arg)?;
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr::UNNAMED_PLACEHOLDER);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("'");
		self.printer.print(&n.get_value());
		self.printer.print("'");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(&n.get_value());
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(&n.get_value());
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(&n.get_value());
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("\"");
		self.printer.print(&n.get_value());
		self.printer.print("\"");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("\"\"\"");
		self.printer.indent()?;
		n.strip_indent_of_lines().forEach(|line| {
			self.printer.println();
			self.printer.print(line);
		});
		self.printer.print("\"\"\"");
		self.printer.unindent()?;
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(&String::valueOf(&n.get_value()));
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("null");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::this_expr::ThisExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_type_name().isPresent() {
			n.get_type_name().get().accept(self, arg);
			self.printer.print(".");
		}
		self.printer.print("this");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::super_expr::SuperExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_type_name().isPresent() {
			n.get_type_name().get().accept(self, arg);
			self.printer.print(".");
		}
		self.printer.print("super");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		// determine whether we do reindenting for aligmnent at all
		// - is it enabled?
		// - are we in a statement where we want the alignment?
		// - are we not directly in the argument list of a method call expression?
		let column_align_first_method_chain: AtomicBoolean = AtomicBoolean::new();
		if self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignFirstMethodChain).isPresent() {
			// pick the kind of expressions where vertically aligning method calls is okay.
			if n.find_ancestor(java::lang::class_of::<Statement>()).map(|p| p.is_return_stmt() || p.is_throw_stmt() || p.is_assert_stmt() || p.is_expression_stmt()).or_else(false) {
				// search for first parent that does not have its child as scope
				let mut c: Node = n;
				let mut p: Optional = c.get_parent_node();
				while p.isPresent() && p.filter(java::lang::class_of::<NodeWithTraversableScope>()::isInstance).map(java::lang::class_of::<NodeWithTraversableScope>()::cast).flatMap(NodeWithTraversableScope::traverseScope).map(c::equals).orElse(false) {
					c = p.get();
					p = c.get_parent_node();
				}
				// check if the parent is a method call and thus we are in an argument list
				column_align_first_method_chain.set(!p.filter(java::lang::class_of::<MethodCallExpr>()::isInstance).isPresent());
			}
		}
		// we are at the last method call of a call chain
		// this means we do not start reindenting for alignment or we undo it
		let last_method_in_call_chain: AtomicBoolean = AtomicBoolean::new(true);
		if column_align_first_method_chain.get() {
			let mut node: Node = n;
			while node.get_parent_node().filter(java::lang::class_of::<NodeWithTraversableScope>()::isInstance).map(java::lang::class_of::<NodeWithTraversableScope>()::cast).flatMap(NodeWithTraversableScope::traverseScope).map(node::equals).orElse(false) {
				node = node.get_parent_node().orElseThrow(AssertionError::new);
				if java::lang::instance_of::<MethodCallExpr>(node) {
					last_method_in_call_chain.set(false);
					break;
				}
			}
		}
		// search whether there is a method call with scope in the scope already
		// this means that we probably started reindenting for alignment there
		let method_call_with_scope_in_scope: AtomicBoolean = AtomicBoolean::new();
		if column_align_first_method_chain.get() {
			let mut s: Optional = n.get_scope();
			while s.filter(java::lang::class_of::<NodeWithTraversableScope>()::isInstance).isPresent() {
				let parent_scope: Optional = s.map(java::lang::class_of::<NodeWithTraversableScope>()::cast).flatMap(NodeWithTraversableScope::traverseScope);
				if s.filter(java::lang::class_of::<MethodCallExpr>()::isInstance).isPresent() && parent_scope.isPresent() {
					method_call_with_scope_in_scope.set(true);
					break;
				}
				s = parent_scope;
			}
		}
		// we have a scope
		// this means we are not the first method in the chain
		n.get_scope().ifPresent(|scope| {
			scope.accept(self, arg);
			if column_align_first_method_chain.get() {
				if method_call_with_scope_in_scope.get() {
					/*  We're a method call on the result of something (method call, property access, ...) that is not stand alone,
	                    and not the first one with scope, like:
	                    we're x() in a.b().x(), or in a=b().c[15].d.e().x().
	                    That means that the "else" has been executed by one of the methods in the scope chain, so that the alignment
	                    is set to the "." of that method.
	                    That means we will align to that "." when we start a new line: */ 
					self.printer.println();
				} else if !last_method_in_call_chain.get() {
					/*  We're the first method call on the result of something in the chain (method call, property access, ...),
	                    but we are not at the same time the last method call in that chain, like:
	                    we're x() in a().x().y(), or in Long.x().y.z(). That means we get to dictate the indent of following method
	                    calls in this chain by setting the cursor to where we are now: just before the "."
	                    that start this method call. */ 
					self.printer.reindent_with_align_to_cursor();
				}
			}
			self.printer.print(".");
		});
		self.print_type_args(n, arg);
		n.get_name().accept(self, arg);
		self.printer.duplicate_indent();
		self.print_arguments(&n.get_arguments(), arg)?;
		self.printer.unindent()?;
		if column_align_first_method_chain.get() && method_call_with_scope_in_scope.get() && last_method_in_call_chain.get() {
			// undo the aligning after the arguments of the last method call are printed
			self.printer.reindent_to_previous_level()?;
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.has_scope() {
			n.get_scope().get().accept(self, arg);
			self.printer.print(".");
		}
		self.printer.print("new ");
		self.print_type_args(n, arg);
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_type_arguments().orElse(null)) {
			self.printer.print(" ");
		}
		n.get_type().accept(self, arg);
		self.print_arguments(&n.get_arguments(), arg)?;
		if n.get_anonymous_class_body().isPresent() {
			self.printer.println(" {");
			self.printer.indent()?;
			self.print_members(&n.get_anonymous_class_body().get(), arg);
			self.printer.unindent()?;
			self.printer.print("}");
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_operator().is_prefix() {
			self.printer.print(&n.get_operator().as_string());
		}
		n.get_expression().accept(self, arg);
		if n.get_operator().is_postfix() {
			self.printer.print(&n.get_operator().as_string());
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		self.print_type_parameters(&n.get_type_parameters(), arg);
		if n.is_generic() {
			self.printer.print(" ");
		}
		n.get_name().accept(self, arg);
		self.printer.print("(");
		n.get_receiver_parameter().ifPresent(|rp| {
			rp.accept(self, arg);
			if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_parameters()) {
				self.printer.print(", ");
			}
		});
		if !n.get_parameters().is_empty() {
			{
				/* final */ let mut i: Iterator = n.get_parameters().iterator();
				while i.hasNext() {
					/* final */ let p: Parameter = i.next();
					p.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(")");
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_thrown_exceptions()) {
			self.printer.print(" throws ");
			{
				/* final */ let mut i: Iterator = n.get_thrown_exceptions().iterator();
				while i.hasNext() {
					/* final */ let name: ReferenceType = i.next();
					name.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(" ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		self.print_type_parameters(&n.get_type_parameters(), arg);
		if n.is_generic() {
			self.printer.print(" ");
		}
		n.get_name().accept(self, arg);
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_thrown_exceptions()) {
			self.printer.print(" throws ");
			{
				/* final */ let mut i: Iterator = n.get_thrown_exceptions().iterator();
				while i.hasNext() {
					/* final */ let name: ReferenceType = i.next();
					name.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(" ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		self.print_type_parameters(&n.get_type_parameters(), arg);
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_type_parameters()) {
			self.printer.print(" ");
		}
		n.get_type().accept(self, arg);
		self.printer.print(" ");
		n.get_name().accept(self, arg);
		self.printer.print("(");
		n.get_receiver_parameter().ifPresent(|rp| {
			rp.accept(self, arg);
			if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_parameters()) {
				self.printer.print(", ");
			}
		});
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_parameters()) {
			{
				/* final */ let mut i: Iterator = n.get_parameters().iterator();
				while i.hasNext() {
					/* final */ let p: Parameter = i.next();
					p.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(")");
		if !crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_thrown_exceptions()) {
			self.printer.print(" throws ");
			{
				/* final */ let mut i: Iterator = n.get_thrown_exceptions().iterator();
				while i.hasNext() {
					/* final */ let name: ReferenceType = i.next();
					name.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		if !n.get_body().isPresent() {
			self.printer.print(";");
		} else {
			self.printer.print(" ");
			n.get_body().get().accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::parameter::Parameter, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		self.print_modifiers(&n.get_modifiers());
		n.get_type().accept(self, arg);
		if n.is_var_args() {
			self.print_annotations(&n.get_var_args_annotations(), false, arg);
			self.printer.print("...");
		}
		if !(n.get_type().is_unknown_type()) {
			self.printer.print(" ");
		}
		n.get_name().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_annotations(&n.get_annotations(), false, arg);
		n.get_type().accept(self, arg);
		self.printer.print(" ");
		n.get_name().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.is_this() {
			self.print_type_args(n, arg);
			self.printer.print("this");
		} else {
			if n.get_expression().isPresent() {
				n.get_expression().get().accept(self, arg);
				self.printer.print(".");
			}
			self.print_type_args(n, arg);
			self.printer.print("super");
		}
		self.print_arguments(&n.get_arguments(), arg)?;
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_parent_node().map(java::lang::class_of::<ExpressionStmt>()::isInstance).orElse(false) {
			self.print_member_annotations(&n.get_annotations(), arg);
		} else {
			self.print_annotations(&n.get_annotations(), false, arg);
		}
		self.print_modifiers(&n.get_modifiers());
		if !n.get_variables().is_empty() {
			n.get_maximum_common_type().ifPresent(|t| t.accept(self, arg));
		}
		self.printer.print(" ");
		{
			/* final */ let mut i: Iterator = n.get_variables().iterator();
			while i.hasNext() {
				/* final */ let v: VariableDeclarator = i.next();
				v.accept(self, arg);
				if i.hasNext() {
					self.printer.print(", ");
				}
			}
		}
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_class_declaration().accept(self, arg);
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_record_declaration().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("assert ");
		n.get_check().accept(self, arg);
		if n.get_message().isPresent() {
			self.printer.print(" : ");
			n.get_message().get().accept(self, arg);
		}
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.println("{");
		if n.get_statements() != null {
			self.printer.indent()?;
			for /* final */ s in n.get_statements() {
				s.accept(self, arg);
				self.printer.println();
			}
		}
		self.print_orphan_comments_ending(n);
		self.printer.unindent()?;
		self.printer.print("}");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_label().accept(self, arg);
		self.printer.print(": ");
		n.get_statement().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_expression().accept(self, arg);
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_switch_node(n, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_switch_node(n, arg);
	}

	fn print_switch_node(&mut self, n: &crate::com::github::javaparser::ast::node_types::switch_node::SwitchNode, arg: &java::lang::Void) {
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("switch(");
		n.get_selector().accept(self, arg);
		self.printer.println(") {");
		if n.get_entries() != null {
			self.indent_if(&self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch).isPresent());
			for /* final */ e in n.get_entries() {
				e.accept(self, arg);
			}
			self.unindent_if(&self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch).isPresent());
		}
		self.printer.print("}");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		// old/new switch
		/* final */ let separator: String = if (n.get_type() == crate::com::github::javaparser::ast::stmt::switch_entry::Type::StatementGroup) { ":" } else { " ->" };
		if crate::com::github::javaparser::utils::utils::Utils::is_null_or_empty(&n.get_labels()) {
			self.printer.print("default" + separator);
		} else {
			self.printer.print("case ");
			{
				/* final */ let mut i: Iterator = n.get_labels().iterator();
				while i.hasNext() {
					/* final */ let label: Expression = i.next();
					label.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
			// `case null, default -> ...` added in JEP 441
			if n.get_labels().is_non_empty() && n.is_default() {
				self.printer.print(", default");
			}
			if n.get_guard().isPresent() {
				self.printer.print(" when ");
				n.get_guard().get().accept(self, arg);
			}
			self.printer.print(separator);
		}
		self.printer.println();
		self.printer.indent()?;
		if n.get_statements() != null {
			for /* final */ s in n.get_statements() {
				s.accept(self, arg);
				self.printer.println();
			}
		}
		self.printer.unindent()?;
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("break");
		n.get_label().ifPresent(|l| self.printer.print(" ").print(&l.get_identifier()));
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("yield ");
		n.get_expression().accept(self, arg);
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("return");
		if n.get_expression().isPresent() {
			self.printer.print(" ");
			n.get_expression().get().accept(self, arg);
		}
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		self.printer.print("enum ");
		n.get_name().accept(self, arg);
		if !n.get_implemented_types().is_empty() {
			self.printer.print(" implements ");
			{
				/* final */ let mut i: Iterator = n.get_implemented_types().iterator();
				while i.hasNext() {
					/* final */ let c: ClassOrInterfaceType = i.next();
					c.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.println(" {");
		self.printer.indent()?;
		if n.get_entries().is_non_empty() {
			// Either we hit the constant amount limit in the configurations, or any of the constants has a comment
			/* final */ let align_vertically: bool = n.get_entries().size() > self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::MaxEnumConstantsToAlignHorizontally).get().as_integer() || n.get_entries().stream().anyMatch(|e| e.get_comment().isPresent());
			self.printer.println();
			{
				/* final */ let mut i: Iterator = n.get_entries().iterator();
				while i.hasNext() {
					/* final */ let e: EnumConstantDeclaration = i.next();
					e.accept(self, arg);
					if i.hasNext() {
						if align_vertically {
							self.printer.println(",");
						} else {
							self.printer.print(", ");
						}
					}
				}
			}
		}
		if !n.get_members().is_empty() {
			self.printer.println(";");
			self.print_members(&n.get_members(), arg);
		} else {
			if !n.get_entries().is_empty() {
				self.printer.println();
			}
		}
		self.printer.unindent()?;
		self.printer.print("}");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		n.get_name().accept(self, arg);
		if !n.get_arguments().is_empty() {
			self.print_arguments(&n.get_arguments(), arg)?;
		}
		if !n.get_class_body().is_empty() {
			self.printer.println(" {");
			self.printer.indent()?;
			self.print_members(&n.get_class_body(), arg);
			self.printer.unindent()?;
			self.printer.println("}");
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.is_static() {
			self.printer.print("static ");
		}
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("if (");
		n.get_condition().accept(self, arg);
		/* final */ let then_block: bool = java::lang::instance_of::<BlockStmt>(n.get_then_stmt());
		if // block statement should start on the same line
		then_block {
			self.printer.print(") ");
		}else {
			self.printer.println(")");
			self.printer.indent()?;
		}
		n.get_then_stmt().accept(self, arg);
		if !then_block {
			self.printer.unindent()?;
		}
		if n.get_else_stmt().isPresent() {
			if then_block {
				self.printer.print(" ");
			}else {self.printer.println();
			}
			/* final */ let else_if: bool = java::lang::instance_of::<IfStmt>(n.get_else_stmt().orElse(null));
			/* final */ let else_block: bool = java::lang::instance_of::<BlockStmt>(n.get_else_stmt().orElse(null));
			if // put chained if and start of block statement on a same level
			else_if || else_block {
				self.printer.print("else ");
			}else {
				self.printer.println("else");
				self.printer.indent()?;
			}
			if n.get_else_stmt().isPresent() {
				n.get_else_stmt().get().accept(self, arg);
			}
			if !(else_if || else_block) {
				self.printer.unindent()?;
			}
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::while_stmt::WhileStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("while (");
		n.get_condition().accept(self, arg);
		self.printer.print(") ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("continue");
		n.get_label().ifPresent(|l| self.printer.print(" ").print(&l.get_identifier()));
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::do_stmt::DoStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("do ");
		n.get_body().accept(self, arg);
		self.printer.print(" while (");
		n.get_condition().accept(self, arg);
		self.printer.print(");");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("for (");
		n.get_variable().accept(self, arg);
		self.printer.print(" : ");
		n.get_iterable().accept(self, arg);
		self.printer.print(") ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::for_stmt::ForStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("for (");
		if n.get_initialization() != null {
			{
				/* final */ let mut i: Iterator = n.get_initialization().iterator();
				while i.hasNext() {
					/* final */ let e: Expression = i.next();
					e.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print("; ");
		if n.get_compare().isPresent() {
			n.get_compare().get().accept(self, arg);
		}
		self.printer.print("; ");
		if n.get_update() != null {
			{
				/* final */ let mut i: Iterator = n.get_update().iterator();
				while i.hasNext() {
					/* final */ let e: Expression = i.next();
					e.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(") ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("throw ");
		n.get_expression().accept(self, arg);
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("synchronized (");
		n.get_expression().accept(self, arg);
		self.printer.print(") ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("try ");
		if !n.get_resources().is_empty() {
			self.printer.print("(");
			let resources: Iterator = n.get_resources().iterator();
			let mut first: bool = true;
			while resources.hasNext() {
				resources.next().accept(self, arg);
				if resources.hasNext() {
					self.printer.print(";");
					self.printer.println();
					if first {
						self.printer.indent()?;
					}
				}
				first = false;
			}
			if n.get_resources().size() > 1 {
				self.printer.unindent()?;
			}
			self.printer.print(") ");
		}
		n.get_try_block().accept(self, arg);
		for /* final */ c in n.get_catch_clauses() {
			c.accept(self, arg);
		}
		if n.get_finally_block().isPresent() {
			self.printer.print(" finally ");
			n.get_finally_block().get().accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print(" catch (");
		n.get_parameter().accept(self, arg);
		self.printer.print(") ");
		n.get_body().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		self.printer.print("@interface ");
		n.get_name().accept(self, arg);
		self.printer.println(" {");
		self.printer.indent()?;
		if n.get_members() != null {
			self.print_members(&n.get_members(), arg);
		}
		self.printer.unindent()?;
		self.printer.print("}");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.print_member_annotations(&n.get_annotations(), arg);
		self.print_modifiers(&n.get_modifiers());
		n.get_type().accept(self, arg);
		self.printer.print(" ");
		n.get_name().accept(self, arg);
		self.printer.print("()");
		if n.get_default_value().isPresent() {
			self.printer.print(" default ");
			n.get_default_value().get().accept(self, arg);
		}
		self.printer.print(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("@");
		n.get_name().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("@");
		n.get_name().accept(self, arg);
		self.printer.print("(");
		n.get_member_value().accept(self, arg);
		self.printer.print(")");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("@");
		n.get_name().accept(self, arg);
		self.printer.print("(");
		if n.get_pairs() != null {
			{
				/* final */ let mut i: Iterator = n.get_pairs().iterator();
				while i.hasNext() {
					/* final */ let m: MemberValuePair = i.next();
					m.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(")");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		n.get_name().accept(self, arg);
		self.printer.print(" = ");
		n.get_value().accept(self, arg);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::comments::line_comment::LineComment, arg: &java::lang::Void) {
		if !self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments).isPresent() {
			return;
		}
		self.printer.print(&n.get_header()).println(&crate::com::github::javaparser::utils::utils::Utils::normalize_eol_in_text_block(&crate::com::github::javaparser::printer::default_pretty_printer_visitor::RTRIM.matcher(&n.get_content()).replaceAll(""), ""));
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::comments::block_comment::BlockComment, arg: &java::lang::Void) {
		if !self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments).isPresent() {
			return;
		}
		/* final */ let comment_content: String = crate::com::github::javaparser::utils::utils::Utils::normalize_eol_in_text_block(&n.get_content(), &self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter).get().as_string());
		// as BlockComment should not be formatted, -1 to preserve any trailing empty line if present
		let lines: [String; _] = comment_content.split("\\R", -1);
		self.printer.print(&n.get_header());
		for i in 0..(lines.length - 1) {
			self.printer.print(lines[i]);
			// Avoids introducing indentation in blockcomments. ie: do not use println() as it would trigger indentation
			// at the next print call.
			self.printer.print(&self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter).get().as_value());
		}
		// last line is not followed by a newline, and simply terminated with `*/`
		self.printer.print(lines[lines.length - 1]);
		self.printer.println(&n.get_footer());
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment, arg: &java::lang::Void) {
		if !self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments).isPresent() {
			return;
		}
		/* final */ let comment_content: String = crate::com::github::javaparser::utils::utils::Utils::normalize_eol_in_text_block(&n.get_content(), &self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter).get().as_string());
		let lines: [String; _] = comment_content.split("\\R");
		for i in 0..(lines.length - 1) {
			self.printer.print(&n.get_header());
			self.printer.print(lines[i]);
			// Avoids introducing indentation in markdown comments. ie: do not use println() as it would trigger
			// indentation
			// at the next print call.
			self.printer.print(&self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter).get().as_value());
		}
		self.printer.print(&n.get_header());
		self.printer.println(lines[lines.length - 1]);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		/* final */ let parameters: NodeList<Parameter> = n.get_parameters();
		/* final */ let print_par: bool = n.is_enclosing_parameters();
		if print_par {
			self.printer.print("(");
		}
		{
			let mut i: Iterator = parameters.iterator();
			while i.hasNext() {
				let p: Parameter = i.next();
				p.accept(self, arg);
				if i.hasNext() {
					self.printer.print(", ");
				}
			}
		}
		if print_par {
			self.printer.print(")");
		}
		self.printer.print(" -> ");
		/* final */ let body: Statement = n.get_body();
		if java::lang::instance_of::<ExpressionStmt>(body) {
			// Print the expression directly
			(body as ExpressionStmt).get_expression().accept(self, arg);
		} else {
			body.accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		let scope: Expression = n.get_scope();
		let identifier: String = n.get_identifier();
		if scope != null {
			n.get_scope().accept(self, arg);
		}
		self.printer.print("::");
		self.print_type_args(n, arg);
		if identifier != null {
			self.printer.print(identifier);
		}
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::type_expr::TypeExpr, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		if n.get_type() != null {
			n.get_type().accept(self, arg);
		}
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) {
		for node in n {
			(node as Node).accept(self, arg);
		}
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		self.print_orphan_comments_before_this_child_node(n)?;
		self.print_comment(&n.get_comment(), arg);
		self.printer.print("import ");
		if n.is_static() {
			self.printer.print("static ");
		}
		if n.is_module() {
			self.printer.print("module ");
		}
		n.get_name().accept(self, arg);
		if n.is_asterisk() {
			self.printer.print(".*");
		}
		self.printer.println(";");
		self.print_orphan_comments_ending(n);
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration, arg: &java::lang::Void) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException) */ {
		self.print_member_annotations(&n.get_annotations(), arg);
		if n.is_open() {
			self.printer.print("open ");
		}
		self.printer.print("module ");
		n.get_name().accept(self, arg);
		self.printer.println(" {").indent()?;
		n.get_directives().accept(self, arg);
		self.printer.unindent()?.println("}");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective, arg: &java::lang::Void) {
		self.printer.print("requires ");
		self.print_modifiers(&n.get_modifiers());
		n.get_name().accept(self, arg);
		self.printer.println(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modules::module_exports_directive::ModuleExportsDirective, arg: &java::lang::Void) {
		self.printer.print("exports ");
		n.get_name().accept(self, arg);
		self.print_pre_post_fix_optional_list(&n.get_module_names(), arg, " to ", ", ", "");
		self.printer.println(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modules::module_provides_directive::ModuleProvidesDirective, arg: &java::lang::Void) {
		self.printer.print("provides ");
		n.get_name().accept(self, arg);
		self.print_pre_post_fix_required_list(&n.get_with(), arg, " with ", ", ", "");
		self.printer.println(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modules::module_uses_directive::ModuleUsesDirective, arg: &java::lang::Void) {
		self.printer.print("uses ");
		n.get_name().accept(self, arg);
		self.printer.println(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::modules::module_opens_directive::ModuleOpensDirective, arg: &java::lang::Void) {
		self.printer.print("opens ");
		n.get_name().accept(self, arg);
		self.print_pre_post_fix_optional_list(&n.get_module_names(), arg, " to ", ", ", "");
		self.printer.println(";");
	}

	pub fn visit(&mut self, n: &crate::com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt, arg: &java::lang::Void) {
		self.printer.print("???;");
	}

	/// Print imports using an import ordering strategy.
	/// Orders imports using the selected ordering strategy, given
	/// by {@code ORDER_IMPORTS} (which forces alphabetic ordering if set),
	/// falling back to {@code SORT_IMPORTS_STRATEGY} (which yields a user-selected ordering),
	/// and finally to {@link DefaultImportOrderingStrategy}, and out them in groups, seperated by
	/// newlines.
	fn print_imports(&mut self, imports: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &java::lang::Void) {
		let mut strategy: ImportOrderingStrategy = DefaultImportOrderingStrategy::new();
		// Get Import strategy from configuration
		let optional_strategy: Optional = self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SortImportsStrategy);
		if optional_strategy.isPresent() {
			let strategy_option: ConfigurationOption = optional_strategy.get();
			if strategy_option.has_value() {
				strategy = strategy_option.as_value();
			}
		}
		// Keep retro-compatibility with option ORDER_IMPORTS.
		let order_imports_option: Optional = self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::OrderImports);
		if order_imports_option.isPresent() {
			strategy.set_sort_imports_alphabetically(true);
		}
		// Sort the imports according to the strategy
		let group_ordered_imports: List = strategy.sort_imports(imports);
		for import_group in group_ordered_imports {
			import_group.accept(self, arg);
			if !import_group.is_empty() {
				self.printer.println();
			}
		}
	}

	/// Print all orphaned comments coming right before {@code node}.
	fn print_orphan_comments_before_this_child_node(&self, node: &crate::com::github::javaparser::ast::node::Node) /* thrown(java.lang.AssertionError | java.lang.RuntimeException) */ {
		if !self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments).isPresent() {
			return;
		}
		if java::lang::instance_of::<Comment>(node) {
			return;
		}
		let parent: Node = node.get_parent_node().orElse(null);
		if parent == null {
			return;
		}
		let everything: List = ArrayList::new(&parent.get_child_nodes());
		crate::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		let mut position_of_the_child: i32 = -1;
		for i in 0..everything.size() {
			// indexOf is by equality, so this is used to index by identity
			if everything.get(i) == node {
				position_of_the_child = i;
				break;
			}
		}
		if position_of_the_child == -1 {
			return Err(AssertionError::new("I am not a child of my parent."));
		}
		let mut position_of_previous_child: i32 = -1;
		{
			let mut i: i32 = position_of_the_child - 1;
			while i >= 0 && position_of_previous_child == -1 {
				if !(java::lang::instance_of::<Comment>(everything.get(i))) {
					position_of_previous_child = i;
				}
				i -= 1;
			}
		}
		for i in position_of_previous_child + 1..position_of_the_child {
			let node_to_print: Node = everything.get(i);
			if !(java::lang::instance_of::<Comment>(node_to_print)) {
				return Err(RuntimeException::new("Expected comment, instead " + node_to_print.getClass() + ". Position of previous child: " + position_of_previous_child + ", position of child " + position_of_the_child));
			}
			node_to_print.accept(self, null);
		}
	}

	/// Print all orphan comments coming at the end of the given {@code node}.
	fn print_orphan_comments_ending(&self, node: &crate::com::github::javaparser::ast::node::Node) {
		if !self.get_option(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments).isPresent() {
			return;
		}
		let everything: List = ArrayList::new(&node.get_child_nodes());
		crate::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		if everything.isEmpty() {
			return;
		}
		let mut comments_at_end: i32 = 0;
		let mut finding_comments: bool = true;
		while finding_comments && comments_at_end < everything.size() {
			let last: Node = everything.get(everything.size() - 1 - comments_at_end);
			finding_comments = (java::lang::instance_of::<Comment>(last));
			if finding_comments {
				comments_at_end += 1;
			}
		}
		for i in 0..comments_at_end {
			everything.get(everything.size() - comments_at_end + i).accept(self, null);
		}
	}

	/// Conditionally increase indent.
	fn indent_if(&self, expr: bool) /* thrown(java.lang.AssertionError) */ {
		if expr {
			self.printer.indent()?;
		}
	}

	/// Conditionally decrease indent.
	fn unindent_if(&self, expr: bool) /* thrown(java.lang.IllegalStateException) */ {
		if expr {
			self.printer.unindent()?;
		}
	}

	/// Get the value of a given configuration option.
	fn get_option(&self, c_option: &crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption) -> java::util::Optional {
		return self.configuration.get(DefaultConfigurationOption::new(c_option));
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for DefaultPrettyPrinterVisitor {}

static RTRIM: java::util::regex::Pattern = Pattern::compile("\\s+$");