use crate::com::github::javaparser::printer::configuration::PrinterConfiguration;

pub trait ConfigurablePrinter: com::github::javaparser::printer::printer::Printer {
	fn set_configuration(&self, configuration: &com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> com::github::javaparser::printer::printer::Printer;

	fn get_configuration(&self) -> com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
}