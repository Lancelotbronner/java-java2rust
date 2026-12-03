use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::DefaultPrinterConfiguration;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use java::util::function::Function;

/// Pretty printer for AST nodes.
pub struct DefaultPrettyPrinter {
	configuration: crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration,
	visitor_factory: java::util::function::Function,
}

impl DefaultPrettyPrinter {
	// static methods
	fn create_default_visitor() -> java::util::function::Function {
		return |config| DefaultPrettyPrinterVisitor::new(config, SourcePrinter::new(config));
	}

	fn create_default_configuration() -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		return DefaultPrinterConfiguration::new();
	}

	pub fn new() -> crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter {
		let mut self_ = DefaultPrettyPrinter::new(&crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter::create_default_configuration());
		self_
	}

	pub fn new(configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter {
		let mut self_ = DefaultPrettyPrinter::new(&crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter::create_default_visitor(), configuration);
		self_
	}

	pub fn new(visitor_factory: &java::util::function::Function, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter {
		let mut self_ = DefaultPrettyPrinter {
			configuration: null,
			visitor_factory: null,
		};

		self_.configuration = configuration;
		self_.visitorFactory = visitor_factory;
		self_
	}

	// Constructors
	// Methods
	/*
	     * Returns the Printer configuration
	     */
	pub fn get_configuration(&self) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		return self.configuration;
	}

	/*
	     * set or update the PrettyPrinter configuration
	     */
	pub fn set_configuration(&mut self, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::printer::Printer {
		self.configuration = configuration;
		return self;
	}

	pub fn print(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		// lazy initialization of visitor which can have a state (like a buffer)
		let visitor: VoidVisitor<Void> = self.visitor_factory.apply(self.configuration);
		node.accept(visitor, null);
		return visitor.toString();
	}
}

impl crate::com::github::javaparser::printer::configurable_printer::ConfigurablePrinter for DefaultPrettyPrinter {}

impl crate::com::github::javaparser::printer::printer::Printer for DefaultPrettyPrinter {}