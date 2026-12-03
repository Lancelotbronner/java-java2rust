use crate::com::github::javaparser::utils::utils::Utils::*;
use crate::com::github::javaparser::printer::pretty_printer::PrettyPrinter;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption;
use crate::com::github::javaparser::printer::configuration::indentation::IndentType;
use java::util::Optional;
use java::util::Set;

/// Configuration options for the {@link PrettyPrinter}.
/// This class is no longer acceptable to use because it is not sufficiently configurable and it is too tied to a specific implementation
/// <p> Use {@link PrinterConfiguration interface or DefaultPrinterConfiguration default implementation } instead.
/// @deprecated This class could be removed in a future version. Use default DefaultPrinterConfiguration.
pub struct PrettyPrinterConfiguration {
	wrapped_configuration: crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration,
}

impl PrettyPrinterConfiguration {
	pub fn new() -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		let mut self_ = PrettyPrinterConfiguration {
			wrapped_configuration: null,
		};

		self_.wrappedConfiguration = DefaultPrinterConfiguration::new();
		self_
	}

	/*
	     * returns the indentation parameters
	     */
	pub fn get_indentation(&self) -> crate::com::github::javaparser::printer::configuration::indentation::Indentation {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::Indentation)).get().as_value();
	}

	pub fn set_indentation(&self, indentation: &crate::com::github::javaparser::printer::configuration::indentation::Indentation) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::Indentation, indentation));
		return self;
	}

	/// @return the string that will be used to indent.
	/// @deprecated (@see Indentation.getIndent())
	pub fn get_indent(&self) -> java::lang::String {
		return self.get_indentation().get_indent();
	}

	/// @return the indentation size.
	/// @deprecated (@see Indentation.size)
	pub fn get_indent_size(&self) -> i32 {
		return self.get_indentation().get_size();
	}

	/// Set the size of the indent in characters.
	/// @deprecated (@see Indentation.size())
	pub fn set_indent_size(&self, indent_size: i32) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		let indentation: Indentation = self.get_indentation().set_size(&crate::com::github::javaparser::utils::utils::Utils::assert_non_negative(indent_size)?);
		self.set_indentation(indentation);
		return self;
	}

	/// Get the type of indent to produce.
	/// @deprecated (@see Indentation.type)
	pub fn get_indent_type(&self) -> crate::com::github::javaparser::printer::configuration::indentation::IndentType {
		return self.get_indentation().get_type();
	}

	/// Set the type of indent to produce.
	/// @deprecated (@see Indentation.type())
	pub fn set_indent_type(&self, indent_type: &crate::com::github::javaparser::printer::configuration::indentation::IndentType) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		let indentation: Indentation = self.get_indentation().set_type(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(indent_type)?);
		self.set_indentation(indentation);
		return self;
	}

	/// Get the tab width for pretty aligning.
	/// @deprecated (@see Indentation.size)
	pub fn get_tab_width(&self) -> i32 {
		return self.get_indentation().get_size();
	}

	/// Set the tab width for pretty aligning.
	/// @deprecated (@see Indentation.size)
	pub fn set_tab_width(&self, tab_width: i32) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.set_indent_size(&crate::com::github::javaparser::utils::utils::Utils::assert_positive(tab_width)?)?;
		return self;
	}

	pub fn is_order_imports(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::OrderImports)).isPresent();
	}

	pub fn is_print_comments(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments)).isPresent();
	}

	pub fn is_ignore_comments(&self) -> bool {
		return !self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments)).isPresent();
	}

	pub fn is_space_around_operators(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators)).isPresent();
	}

	pub fn is_print_javadoc(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintJavadoc)).isPresent();
	}

	pub fn is_column_align_parameters(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignParameters)).isPresent();
	}

	pub fn is_column_align_first_method_chain(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignFirstMethodChain)).isPresent();
	}

	pub fn is_indent_case_in_switch(&self) -> bool {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch)).isPresent();
	}

	/// When true, all comments will be printed, unless printJavadoc is false, then only line and block comments will be
	/// printed.
	pub fn set_print_comments(&mut self, print_comments: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if print_comments { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments)) };
		return self;
	}

	/// When true, Javadoc will be printed.
	pub fn set_print_javadoc(&mut self, print_javadoc: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if print_javadoc { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintJavadoc)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintJavadoc)) };
		return self;
	}

	/// Set if there should be spaces between operators
	pub fn set_space_around_operators(&mut self, space_around_operators: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if space_around_operators { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators)) };
		return self;
	}

	pub fn set_column_align_parameters(&mut self, column_align_parameters: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if column_align_parameters { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignParameters)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignParameters)) };
		return self;
	}

	pub fn set_column_align_first_method_chain(&mut self, column_align_first_method_chain: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if column_align_first_method_chain { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignFirstMethodChain)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::ColumnAlignFirstMethodChain)) };
		return self;
	}

	pub fn set_indent_case_in_switch(&mut self, indent_in_switch: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if indent_in_switch { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch)) };
		return self;
	}

	pub fn get_end_of_line_character(&self) -> java::lang::String {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter)).get().as_value();
	}

	/// Set the character to append when a line should end. Example values: "\n", "\r\n", "".
	pub fn set_end_of_line_character(&self, end_of_line_character: &java::lang::String) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter, end_of_line_character));
		return self;
	}

	/// When true, orders imports by alphabetically.
	pub fn set_order_imports(&mut self, order_imports: bool) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.wrapped_configuration = if order_imports { self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::OrderImports)) } else { self.remove_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::OrderImports)) };
		return self;
	}

	pub fn get_max_enum_constants_to_align_horizontally(&self) -> i32 {
		return self.wrapped_configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::MaxEnumConstantsToAlignHorizontally)).get().as_integer();
	}

	/// By default enum constants get aligned like this:
	/// <pre>
	/// enum X {
	/// A, B, C, D
	/// }
	/// </pre>
	/// until the amount of constants passes this currentValue (5 by default).
	/// Then they get aligned like this:
	/// <pre>
	/// enum X {
	/// A,
	/// B,
	/// C,
	/// D,
	/// E,
	/// F,
	/// G
	/// }
	/// </pre>
	/// Set it to a large number to always align horizontally.
	/// Set it to 1 or less to always align vertically.
	pub fn set_max_enum_constants_to_align_horizontally(&self, max_enum_constants_to_align_horizontally: i32) -> crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration {
		self.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::MaxEnumConstantsToAlignHorizontally, max_enum_constants_to_align_horizontally));
		return self;
	}

	pub fn add_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		return self.wrapped_configuration.add_option(option);
	}

	pub fn is_activated(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> bool {
		return self.wrapped_configuration.is_activated(option);
	}

	pub fn get(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> java::util::Optional {
		return self.wrapped_configuration.get(option);
	}

	pub fn get(&self) -> java::util::Set {
		return self.wrapped_configuration.get();
	}

	pub fn remove_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		return self.wrapped_configuration.remove_option(option);
	}
}

impl crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration for PrettyPrinterConfiguration {}