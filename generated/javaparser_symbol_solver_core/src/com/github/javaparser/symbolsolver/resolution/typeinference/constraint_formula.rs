use crate::com::github::javaparser::symbolsolver::resolution::typeinference::*;
use java::lang::*;
use java::util::Arrays;
use java::util::LinkedList;
use java::util::List;

/// Constraint formulas are assertions of compatibility or subtyping that may involve inference variables.
/// @author Federico Tomassetti
pub struct ConstraintFormula;

impl ConstraintFormula {
	/// A formula is reduced to one or both of:
	/// i) A bound or bound set, which is to be incorporated with the "current" bound set. Initially, the current bound
	/// set is empty.
	/// ii) Further constraint formulas, which are to be reduced recursively.
	pub fn reduce(&self, current_bound_set: &BoundSet) -> ReductionResult {}
}

pub struct ReductionResult {
	bound_set: BoundSet,
	constraint_formulas: List,
}

impl ReductionResult {
	pub fn get_bound_set(&self) -> BoundSet {
		return self.bound_set;
	}

	pub fn get_constraint_formulas(&self) -> List {
		return self.constraint_formulas;
	}

	pub fn empty() -> ReductionResult {
		return ReductionResult::new();
	}

	pub fn with_constraint(&self, constraint_formula: &ConstraintFormula) -> ReductionResult {
		let new_instance: ReductionResult = ReductionResult::new();
		new_instance.boundSet = self.boundSet;
		new_instance.constraintFormulas = LinkedList::new();
		new_instance.constraintFormulas.addAll(self.constraintFormulas);
		new_instance.constraintFormulas.add(constraint_formula);
		return new_instance;
	}

	pub fn with_bound(&self, bound: &Bound) -> ReductionResult {
		let new_instance: ReductionResult = ReductionResult::new();
		new_instance.boundSet = self.boundSet.with_bound(bound);
		new_instance.constraintFormulas = self.constraintFormulas;
		return new_instance;
	}

	fn new() -> ReductionResult {
		let mut self_ = ReductionResult {
			bound_set: null,
			constraint_formulas: null,
		};

		self_.boundSet = BoundSet::empty();
		self_.constraintFormulas = LinkedList::new();
		self_
	}

	pub fn true_result() -> ReductionResult {
		return ReductionResult::empty();
	}

	pub fn false_result() -> ReductionResult {
		return ReductionResult::empty().with_bound(&Bound::false_bound());
	}

	pub fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ReductionResult = o as ReductionResult;
		if !self.bound_set.equals(that.boundSet) {
			return false;
		}
		return self.constraint_formulas.equals(that.constraintFormulas);
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.bound_set.hash_code();
		result = 31 * result + self.constraint_formulas.hashCode();
		return result;
	}

	pub fn to_string(&self) -> String {
		return "ReductionResult{" + "boundSet=" + self.bound_set + ", constraintFormulas=" + self.constraint_formulas + '}';
	}

	pub fn get_constraint(&self, index: i32) -> ConstraintFormula {
		if self.constraint_formulas.size() <= index {
			return Err(IllegalArgumentException::new("Constraint with index " + index + " is not available as there are " + self.constraint_formulas.size() + " constraints"));
		}
		return self.constraint_formulas.get(index);
	}

	pub fn one_constraint(constraint_formula: &ConstraintFormula) -> ReductionResult {
		return ReductionResult::empty().with_constraint(constraint_formula);
	}

	pub fn with_constraints(constraints: &[ConstraintFormula]) -> ReductionResult {
		return ReductionResult::with_constraints(&Arrays::asList(constraints));
	}

	pub fn one_bound(bound: &Bound) -> ReductionResult {
		return ReductionResult::empty().with_bound(bound);
	}

	pub fn with_constraints(constraints: &List) -> ReductionResult {
		let reduction_result: ReductionResult = ReductionResult::new();
		reduction_result.constraintFormulas.addAll(constraints);
		return reduction_result;
	}

	pub fn bounds(bounds: &BoundSet) -> ReductionResult {
		let reduction_result: ReductionResult = ReductionResult::new();
		reduction_result.boundSet = bounds;
		return reduction_result;
	}
}