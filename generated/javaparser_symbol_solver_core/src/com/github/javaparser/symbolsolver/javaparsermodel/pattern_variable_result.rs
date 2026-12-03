use javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use java::util::LinkedList;
use java::util::List;

pub struct PatternVariableResult {
	variables_introduced_if_true: java::util::List,
	variables_introduced_if_false: java::util::List,
}

impl PatternVariableResult {
	pub fn new(variables_introduced_if_true: &java::util::LinkedList, variables_introduced_if_false: &java::util::LinkedList) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		let mut self_ = PatternVariableResult {
			variables_introduced_if_true: null,
			variables_introduced_if_false: null,
		};

		self_.variablesIntroducedIfTrue = variables_introduced_if_true;
		self_.variablesIntroducedIfFalse = variables_introduced_if_false;
		self_
	}

	pub fn new() -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		let mut self_ = PatternVariableResult {
			variables_introduced_if_true: null,
			variables_introduced_if_false: null,
		};

		self_.variables_introduced_if_true = LinkedList::new();
		self_.variables_introduced_if_false = LinkedList::new();
		self_
	}

	pub fn get_variables_introduced_if_true(&self) -> java::util::List {
		return self.variables_introduced_if_true;
	}

	pub fn get_variables_introduced_if_false(&self) -> java::util::List {
		return self.variables_introduced_if_false;
	}

	pub fn add_variables_introduced_if_true(&self, patterns: &java::util::List) {
		self.variables_introduced_if_true.addAll(patterns);
	}

	pub fn add_variables_introduced_if_false(&self, patterns: &java::util::List) {
		self.variables_introduced_if_false.addAll(patterns);
	}

	pub fn clear_variables_introduced_if_true(&self) {
		self.variables_introduced_if_true.clear();
	}

	pub fn clear_variables_introduced_if_false(&self) {
		self.variables_introduced_if_false.clear();
	}

	pub fn swap_true_and_false(&mut self) {
		let temp: List = self.variables_introduced_if_true;
		self.variables_introduced_if_true = self.variables_introduced_if_false;
		self.variables_introduced_if_false = temp;
	}
}