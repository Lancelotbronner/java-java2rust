use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;

/// /// Expression rendering entry point. Statement and expression entry points share
/// /// the visitor's formatting and name-resolution rules, while keeping their callers explicit.
struct RustExpressionRenderer {
	transpiler: crate::java2rust::java_transpiler::JavaTranspiler,
}

impl RustExpressionRenderer {
	fn new(transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> crate::java2rust::rust_expression_renderer::RustExpressionRenderer {
		let mut self_ = RustExpressionRenderer {
			transpiler: null,
		};

		self_.transpiler = transpiler;
		self_
	}

	fn render(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, slice_site: bool) -> java::lang::String {
		let visitor: RustVisitor = RustVisitor::new(self.transpiler);
		visitor.sliceSite = slice_site;
		expression.accept(visitor, null);
		return visitor.to_string();
	}
}