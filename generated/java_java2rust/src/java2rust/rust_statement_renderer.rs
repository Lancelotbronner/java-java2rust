use javaparser_core::com::github::javaparser::ast::stmt::statement::Statement;
// use org::jspecify::annotations::Nullable;  // no such package in this run

/// /// Statement rendering entry point sharing the visitor's output and analysis context.
struct RustStatementRenderer {
	transpiler: crate::java2rust::java_transpiler::JavaTranspiler,
}

impl RustStatementRenderer {
	fn new(transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> crate::java2rust::rust_statement_renderer::RustStatementRenderer {
		let mut self_ = RustStatementRenderer {
			transpiler: null,
		};

		self_.transpiler = transpiler;
		self_
	}

	fn render(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, method: &crate::java2rust::function_info::FunctionInfo) -> java::lang::String {
		let visitor: RustVisitor = RustVisitor::new(self.transpiler);
		visitor.method = method;
		if method != null {
			visitor.item = method.item();
		}
		statement.accept(visitor, null);
		return visitor.to_string();
	}
}