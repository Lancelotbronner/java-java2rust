use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use java::io::IOException;
use java::io::PrintWriter;
use java::io::StringWriter;
use java::util::function::Supplier;

/// To avoid dependencies on logging frameworks, we have invented yet another logging framework :-)
/// <p>
/// See <a href="http://javaparser.org/javaparsers-logging-framework-in-one-file/">a blog about this</a>
pub struct Log;

impl Log {
	/// Change how logging is handled. You can set your own implementation that forwards to your logging library.
	pub fn set_adapter(adapter: &crate::com::github::javaparser::utils::log::Adapter) {
		crate::com::github::javaparser::utils::log::CURRENT_ADAPTER = adapter;
	}

	/// For logging information that may help solving a problem.
	pub fn trace(format: &java::lang::String, args: &[java::util::function::Supplier]) {
		crate::com::github::javaparser::utils::log::CURRENT_ADAPTER.trace(&crate::com::github::javaparser::utils::log::Log::make_formatting_supplier(format, args));
	}

	fn make_formatting_supplier(format: &java::lang::String, args: &[java::util::function::Supplier]) -> java::util::function::Supplier {
		return || {
			let objects: [Option<Object>; args.length] = [None; args.length];
			for i in 0..args.length {
				objects[i] = args[i].get();
			}
			return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f(format, objects);
		};
	}

	/// For logging things that are nice to see scrolling by.
	pub fn info(format: &java::lang::String, args: &[java::util::function::Supplier]) {
		crate::com::github::javaparser::utils::log::CURRENT_ADAPTER.info(&crate::com::github::javaparser::utils::log::Log::make_formatting_supplier(format, args));
	}

	/// For drawing attention to an error.
	pub fn error(throwable: &java::lang::Throwable) {
		crate::com::github::javaparser::utils::log::CURRENT_ADAPTER.error(|| throwable, || null);
	}

	/// For drawing attention to an error that you don't have an exception for.
	pub fn error(throwable: &java::lang::Throwable, format: &java::lang::String, args: &[java::util::function::Supplier]) {
		crate::com::github::javaparser::utils::log::CURRENT_ADAPTER.error(|| throwable, &crate::com::github::javaparser::utils::log::Log::make_formatting_supplier(format, args));
	}

	/// For drawing attention to an error that you don't have an exception for.
	pub fn error(format: &java::lang::String, args: &[java::util::function::Supplier]) {
		crate::com::github::javaparser::utils::log::CURRENT_ADAPTER.error(|| null, &crate::com::github::javaparser::utils::log::Log::make_formatting_supplier(format, args));
	}
}

static CURRENT_ADAPTER: crate::com::github::javaparser::utils::log::Adapter = SilentAdapter::new();

/// This adapter logs to standard out and standard error.
pub struct StandardOutStandardErrorAdapter;

impl StandardOutStandardErrorAdapter {
	pub fn info(&self, message_supplier: &java::util::function::Supplier) {
		System::out.println(&message_supplier.get());
	}

	pub fn trace(&self, message_supplier: &java::util::function::Supplier) {
		System::out.println(&message_supplier.get());
	}

	pub fn error(&self, throwable_supplier: &java::util::function::Supplier, message_supplier: &java::util::function::Supplier) /* thrown(java.lang.AssertionError) */ {
		let throwable: Throwable = throwable_supplier.get();
		let message: String = message_supplier.get();
		if message == null {
			System::err.println(&throwable.getMessage());
			self.print_stack_trace(throwable)?;
		} else if throwable == null {
			System::err.println(message);
		} else {
			System::err.println(message + ":" + throwable.getMessage());
			self.print_stack_trace(throwable)?;
		}
	}

	fn print_stack_trace(&self, throwable: &java::lang::Throwable) /* thrown(java.lang.AssertionError) */ {
		let r0 = 'try0: {
			{ let sw: StringWriter = StringWriter::new();
			let pw: PrintWriter = PrintWriter::new(sw); throwable.printStackTrace(pw);
			self.trace(sw::toString); }
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try0 Err(AssertionError::new("Error in logging library"));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}
}

impl crate::com::github::javaparser::utils::log::Adapter for StandardOutStandardErrorAdapter {}

/// This adapter logs nothing.
pub struct SilentAdapter;

impl SilentAdapter {
	pub fn info(&self, message_supplier: &java::util::function::Supplier) {}

	pub fn trace(&self, message_supplier: &java::util::function::Supplier) {}

	pub fn error(&self, throwable_supplier: &java::util::function::Supplier, message_supplier: &java::util::function::Supplier) {}
}

impl crate::com::github::javaparser::utils::log::Adapter for SilentAdapter {}

pub trait Adapter {
	fn info(&self, message: &java::util::function::Supplier);

	fn trace(&self, message: &java::util::function::Supplier);

	/// Both can supply a null.
	fn error(&self, throwable_supplier: &java::util::function::Supplier, message_supplier: &java::util::function::Supplier);
}