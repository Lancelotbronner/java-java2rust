use crate::com::github::javaparser::printer::printer::Printer;
use crate::com::github::javaparser::printer::configuration::indentation::IndentType;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::Arrays;
use java::util::HashSet;
use java::util::Optional;
use java::util::Set;

/// Configuration options for the {@link Printer}.
pub struct DefaultPrinterConfiguration {
	default_options: java::util::Set = HashSet::new(&Arrays::asList(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintComments.defaultValue), DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintJavadoc, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::PrintJavadoc.defaultValue), DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::SpaceAroundOperators.defaultValue), DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::IndentCaseInSwitch.defaultValue), DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::MaxEnumConstantsToAlignHorizontally, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::MaxEnumConstantsToAlignHorizontally.defaultValue), DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter.defaultValue), DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::Indentation, crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::Indentation.defaultValue))),
}

impl DefaultPrinterConfiguration {
	pub fn new() -> crate::com::github::javaparser::printer::configuration::default_printer_configuration::DefaultPrinterConfiguration {
		let mut self_ = DefaultPrinterConfiguration {
			..
		};
		self_
	}

	// contains all available options
	/*
	     * add the specified option if it does not exist or replace the existing option
	     */
	pub fn add_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		self.remove_option(option);
		self.default_options.add(option);
		return self;
	}

	/*
	     * remove the specified option
	     */
	pub fn remove_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		self.default_options.remove(option);
		return self;
	}

	/*
	     * True if an option is activated
	     */
	pub fn is_activated(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> bool {
		return self.default_options.contains(option);
	}

	/*
	     * returns the specified option
	     */
	pub fn get(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> java::util::Optional {
		return self.default_options.stream().filter(|o| o.equals(option)).findFirst();
	}

	/// returns all options configured
	pub fn get(&self) -> java::util::Set {
		return self.default_options;
	}
}

impl crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration for DefaultPrinterConfiguration {}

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
	pub fn default_value(self) -> java::lang::Object {
		match self {
			ConfigOption::OrderImports => java::lang::class_of::<Boolean>(),
			ConfigOption::SortImportsStrategy => java::lang::class_of::<ImportOrderingStrategy>(),
			ConfigOption::PrintComments => java::lang::class_of::<Boolean>(),
			ConfigOption::PrintJavadoc => java::lang::class_of::<Boolean>(),
			ConfigOption::SpaceAroundOperators => java::lang::class_of::<Boolean>(),
			ConfigOption::ColumnAlignParameters => java::lang::class_of::<Boolean>(),
			ConfigOption::ColumnAlignFirstMethodChain => java::lang::class_of::<Boolean>(),
			ConfigOption::IndentCaseInSwitch => java::lang::class_of::<Boolean>(),
			ConfigOption::MaxEnumConstantsToAlignHorizontally => java::lang::class_of::<Integer>(),
			ConfigOption::EndOfLineCharacter => java::lang::class_of::<String>(),
			ConfigOption::Indentation => java::lang::class_of::<Indentation>(),
			ConfigOption::IndentPrintArraysOfAnnotations => java::lang::class_of::<Boolean>(),
		}
	}

	pub fn r#type(self) -> java::lang::Class {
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
			ConfigOption::EndOfLineCharacter => crate::com::github::javaparser::utils::line_separator::LineSeparator::System.as_raw_string(),
			ConfigOption::Indentation => Indentation::new(crate::com::github::javaparser::printer::configuration::indentation::IndentType::Spaces, 4),
			ConfigOption::IndentPrintArraysOfAnnotations => (),
		}
	}
}