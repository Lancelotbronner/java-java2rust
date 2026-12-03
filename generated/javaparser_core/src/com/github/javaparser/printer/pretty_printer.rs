use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use java::util::function::Function;

/// Pretty printer for AST nodes.
/// This class is no longer acceptable to use because it is not sufficiently configurable and it is too tied to a specific implementation
/// <p> Use {@link Printer interface or DefaultPrettyPrinter default implementation } instead.
/// @deprecated This class could be removed in a future version. Use default DefaultPrettyPrinter.
pub struct PrettyPrinter {
	configuration: crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration,
	visitor_factory: java::util::function::Function,
}

impl PrettyPrinter {
	pub fn new() -> crate::com::github::javaparser::printer::pretty_printer::PrettyPrinter {
		let mut self_ = PrettyPrinter::new(PrettyPrinterConfiguration::new());
		self_
	}

	pub fn new(configuration: &crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration) -> crate::com::github::javaparser::printer::pretty_printer::PrettyPrinter {
		let mut self_ = PrettyPrinter::new(configuration, PrettyPrintVisitor::new);
		self_
	}

	pub fn new(configuration: &crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration, visitor_factory: &java::util::function::Function) -> crate::com::github::javaparser::printer::pretty_printer::PrettyPrinter {
		let mut self_ = PrettyPrinter {
			configuration: null,
			visitor_factory: null,
		};

		self_.configuration = configuration;
		self_.visitorFactory = visitor_factory;
		self_
	}

	/*
	     * Returns the PrettyPrinter configuration
	     */
	pub fn get_configuration(&self) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		return self.configuration;
	}

	/*
	     * set or update the PrettyPrinter configuration
	     */
	pub fn set_configuration(&mut self, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::printer::Printer {
		if !(java::lang::instance_of::<PrettyPrinterConfiguration>(configuration)) {
			return Err(IllegalArgumentException::new("PrettyPrinter must be configured with a PrettyPrinterConfiguration class"));
		}
		self.configuration = configuration;
		return self;
	}

	pub fn print(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		/* final */ let visitor: VoidVisitor<Void> = self.visitor_factory.apply(self.configuration as PrettyPrinterConfiguration);
		node.accept(visitor, null);
		return visitor.toString();
	}
}

impl crate::com::github::javaparser::printer::configurable_printer::ConfigurablePrinter for PrettyPrinter {}

impl crate::com::github::javaparser::printer::printer::Printer for PrettyPrinter {}