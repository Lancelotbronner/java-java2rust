use crate::com::github::javaparser::printer::Printer;
use crate::com::github::javaparser::printer::configuration::Indentation::IndentType;
use crate::com::github::javaparser::utils::LineSeparator;
use java::util::Arrays;
use java::util::HashSet;
use java::util::Optional;
use java::util::Set;

/// Configuration options for the {@link Printer}.
pub struct DefaultPrinterConfiguration {
	default_options: HashSet<com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption>,
}

impl DefaultPrinterConfiguration {
	pub fn new() -> com::github::javaparser::printer::configuration::default_printer_configuration::DefaultPrinterConfiguration {}

	// contains all available options
	/*
	     * add the specified option if it does not exist or replace the existing option
	     */
	pub fn add_option(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		self.remove_option(option);
		self.default_options.add(option);
		return self;
	}

	/*
	     * remove the specified option
	     */
	pub fn remove_option(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		self.default_options.remove(option);
		return self;
	}

	/*
	     * True if an option is activated
	     */
	pub fn is_activated(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> bool {
		return self.default_options.contains(option);
	}

	/*
	     * returns the specified option
	     */
	pub fn get(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> /* Java */ java::util::Optional /**/ {
		return self.default_options.stream().filter(|o| o.equals(option)).findFirst();
	}

	/// returns all options configured
	pub fn get(&self) -> HashSet<com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption> {
		return self.default_options;
	}
}

impl com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration for DefaultPrinterConfiguration {}

pub enum ConfigOption {
	OrderImports,
	SortImportsStrategy,
	PrintComments,
	PrintJavadoc,
	SpaceAroundOperators,
	ColumnAlignParameters,
	ColumnAlignFirstMethodChain,
	IndentCaseInSwitch,
	MaxEnumConstantsToAlignHorizontally,
	EndOfLineCharacter,
	Indentation,
	IndentPrintArraysOfAnnotations
}

impl ConfigOption {
	pub fn default_value(self) -> () {
		match self {
			ConfigOption::OrderImports => bool.class,
			ConfigOption::SortImportsStrategy => ImportOrderingStrategy.class,
			ConfigOption::PrintComments => bool.class,
			ConfigOption::PrintJavadoc => bool.class,
			ConfigOption::SpaceAroundOperators => bool.class,
			ConfigOption::ColumnAlignParameters => bool.class,
			ConfigOption::ColumnAlignFirstMethodChain => bool.class,
			ConfigOption::IndentCaseInSwitch => bool.class,
			ConfigOption::MaxEnumConstantsToAlignHorizontally => i32.class,
			ConfigOption::EndOfLineCharacter => String.class,
			ConfigOption::Indentation => Indentation.class,
			ConfigOption::IndentPrintArraysOfAnnotations => bool.class,
		}
	}

	pub fn type_(self) -> /* Java */ java::lang::Class /**/ {
		match self {
			ConfigOption::OrderImports => (),
			ConfigOption::SortImportsStrategy => (),
			ConfigOption::PrintComments => (),
			ConfigOption::PrintJavadoc => (),
			ConfigOption::SpaceAroundOperators => (),
			ConfigOption::ColumnAlignParameters => (),
			ConfigOption::ColumnAlignFirstMethodChain => (),
			ConfigOption::IndentCaseInSwitch => (),
			ConfigOption::MaxEnumConstantsToAlignHorizontally => Integer::valueOf(5),
			ConfigOption::EndOfLineCharacter => LineSeparator::SYSTEM.as_raw_string(),
			ConfigOption::Indentation => Indentation::new(IndentType::SPACES, 4),
			ConfigOption::IndentPrintArraysOfAnnotations => (),
		}
	}
}