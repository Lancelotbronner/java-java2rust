use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub struct ConstraintFormulaSet {
	constraint_formulas: java::util::List,
}

impl ConstraintFormulaSet {
	pub fn with_constraint(&self, constraint_formula: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula_set::ConstraintFormulaSet {
		let new_instance: ConstraintFormulaSet = ConstraintFormulaSet::new();
		new_instance.constraintFormulas.addAll(self.constraintFormulas);
		new_instance.constraintFormulas.add(constraint_formula);
		return new_instance;
	}

	pub fn empty() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula_set::ConstraintFormulaSet {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula_set::EMPTY;
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula_set::ConstraintFormulaSet {
		let mut self_ = ConstraintFormulaSet {
			constraint_formulas: null,
		};

		self_.constraint_formulas = LinkedList::new();
		self_
	}

	/// Takes a compatibility assertion about an expression or type, called a constraint formula, and reduces it to a
	/// set of bounds on inference variables. Often, a constraint formula reduces to other constraint formulas,
	/// which must be recursively reduced. A procedure is followed to identify these additional constraint formulas and,
	/// ultimately, to express via a bound set the conditions under which the choices for inferred types would render
	/// each constraint formula true.
	pub fn reduce(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		let constraints: List = LinkedList::new(self.constraint_formulas);
		let bound_set: BoundSet = BoundSet::empty();
		while constraints.size() > 0 {
			let constraint_formula: ConstraintFormula = constraints.remove(0);
			let reduction_result: ReductionResult = constraint_formula.reduce(bound_set);
			constraints.addAll(&reduction_result.get_constraint_formulas());
			bound_set.incorporate(&reduction_result.get_bound_set(), type_solver)?;
		}
		return bound_set;
	}

	pub fn is_empty(&self) -> bool {
		return self.constraint_formulas.isEmpty();
	}
}

static EMPTY: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula_set::ConstraintFormulaSet = ConstraintFormulaSet::new();