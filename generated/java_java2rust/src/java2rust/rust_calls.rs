use javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use java::util::LinkedHashSet;
use java::util::Objects;
use java::util::Set;

pub struct RustCalls {
	callers: java::util::Set = LinkedHashSet::new(),
	callees: java::util::Set = LinkedHashSet::new(),
	self_calls: java::util::Set = LinkedHashSet::new(),
	unresolved_calls: java::util::Set = LinkedHashSet::new(),
}

impl RustCalls {
	pub fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.callees.clear();
		self.unresolved_calls.stream().map(transpiler.registry::method).filter(Objects::nonNull).for_each(callees::add);
		self.unresolved_calls.clear();
		self.callees.forEach(self::addCaller);
	}

	pub fn add_caller(&self, caller: &crate::java2rust::function_info::FunctionInfo) {
		self.callers.add(caller);
	}

	/// /// {@code onSelf}: whether the call's receiver is the enclosing instance.
	pub fn add_callee(&self, expr: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, on_self: bool) {
		/* final */ let resolved: ResolvedMethodDeclaration = expr.resolve();
		self.unresolved_calls.add(resolved);
		// can never be what forces `&mut self` on the caller.
		if on_self && !resolved.is_static() {
			self.self_calls.add(resolved);
		}
	}
}