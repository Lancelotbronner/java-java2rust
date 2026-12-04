use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::*;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::captures_bound::CapturesBound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::false_bound::FalseBound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::same_as_bound::SameAsBound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::subtype_of_bound::SubtypeOfBound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_same_as_type::TypeSameAsType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_subtype_of_type::TypeSubtypeOfType;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::util;
use java::util::function::Predicate;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct BoundSet {
	bounds: java::util::List = LinkedList::new(),
}

impl BoundSet {
	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let bound_set: BoundSet = o as BoundSet;
		return HashSet::new(self.bounds).equals(HashSet::new(bound_set.bounds));
	}

	pub fn hash_code(&self) -> i32 {
		return self.bounds.hashCode();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "BoundSet{" + "bounds=" + self.bounds + '}';
	}

	/// It is sometimes convenient to refer to an empty bound set with the symbol true; this is merely out of
	/// convenience, and the two are interchangeable.
	pub fn is_true(&self) -> bool {
		return self.bounds.isEmpty();
	}

	pub fn empty() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::EMPTY;
	}

	pub fn with_bound(&self, bound: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		if self.bounds.contains(bound) {
			return self;
		}
		let bound_set: BoundSet = BoundSet::new();
		bound_set.bounds.addAll(self.bounds);
		bound_set.bounds.add(bound);
		return bound_set;
	}

	fn find_pair_same_as(&self, condition: &java::util::function::Predicate) -> java::util::Optional {
		for i in 0..self.bounds.size() {
			let bi: Bound = self.bounds.get(i);
			if java::lang::instance_of::<SameAsBound>(bi) {
				let si: SameAsBound = bi as SameAsBound;
				for j in i + 1..self.bounds.size() {
					let bj: Bound = self.bounds.get(j);
					if java::lang::instance_of::<SameAsBound>(bj) {
						let sj: SameAsBound = bj as SameAsBound;
						let pair: Pair<SameAsBound, SameAsBound> = Pair<SameAsBound, SameAsBound>::new(si, sj);
						if condition.test(pair) {
							return Optional::of(pair);
						}
					}
				}
			}
		}
		return Optional::empty();
	}

	pub fn is_empty(&self) -> bool {
		return self.bounds.isEmpty();
	}

	fn for_each_pair_same_as<T>(&self, processor: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::Processor, initial_value: T) -> T {
		let mut current_value: T = initial_value;
		for i in 0..self.bounds.size() {
			let bi: Bound = self.bounds.get(i);
			if java::lang::instance_of::<SameAsBound>(bi) {
				let si: SameAsBound = bi as SameAsBound;
				for j in i + 1..self.bounds.size() {
					let bj: Bound = self.bounds.get(j);
					if java::lang::instance_of::<SameAsBound>(bj) {
						let sj: SameAsBound = bj as SameAsBound;
						current_value = processor.process(si, sj, current_value);
					}
				}
			}
		}
		return current_value;
	}

	fn for_each_pair_same_and_subtype<T>(&self, processor: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::Processor, initial_value: T) -> T {
		let mut current_value: T = initial_value;
		for i in 0..self.bounds.size() {
			let bi: Bound = self.bounds.get(i);
			if java::lang::instance_of::<SameAsBound>(bi) {
				let si: SameAsBound = bi as SameAsBound;
				for j in i + 1..self.bounds.size() {
					let bj: Bound = self.bounds.get(j);
					if java::lang::instance_of::<SubtypeOfBound>(bj) {
						let sj: SubtypeOfBound = bj as SubtypeOfBound;
						current_value = processor.process(si, sj, current_value);
					}
				}
			}
		}
		return current_value;
	}

	fn for_each_pair_subtype_and_subtype<T>(&self, processor: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::Processor, initial_value: T) -> T {
		let mut current_value: T = initial_value;
		for i in 0..self.bounds.size() {
			let bi: Bound = self.bounds.get(i);
			if java::lang::instance_of::<SubtypeOfBound>(bi) {
				let si: SubtypeOfBound = bi as SubtypeOfBound;
				for j in i + 1..self.bounds.size() {
					let bj: Bound = self.bounds.get(j);
					if java::lang::instance_of::<SubtypeOfBound>(bj) {
						let sj: SubtypeOfBound = bj as SubtypeOfBound;
						current_value = processor.process(si, sj, current_value);
					}
				}
			}
		}
		return current_value;
	}

	fn are_same_type_inference(&self, a: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, b: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return a.is_inference_variable() && b.is_inference_variable() && a.equals(b);
	}

	fn find_pairs_of_common_ancestors(&self, r1: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType, r2: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> java::util::List {
		let set1: List = LinkedList::new();
		set1.add(r1);
		set1.addAll(&r1.get_all_ancestors());
		let set2: List = LinkedList::new();
		set2.add(r2);
		set2.addAll(&r2.get_all_ancestors());
		let pairs: List = LinkedList::new();
		for rt_from1 in set1 {
			for rt_from2 in set2 {
				let rt_from1_type_declaration: Optional = rt_from1.get_type_declaration();
				let rt_from2_type_declaration: Optional = rt_from2.get_type_declaration();
				if rt_from1_type_declaration.isPresent() && rt_from2_type_declaration.isPresent() {
					if rt_from1_type_declaration.get().equals(&rt_from2_type_declaration.get()) {
						pairs.add(Pair::new(rt_from1, rt_from2));
					}
				}
			}
		}
		return pairs;
	}

	/// Maintains a set of inference variable bounds, ensuring that these are consistent as new bounds are added.
	/// Because the bounds on one variable can sometimes impact the possible choices for another variable, this process
	/// propagates bounds between such interdependent variables.
	pub fn incorporate(&self, other_bounds: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		let mut new_bound_set: BoundSet = self;
		for b in other_bounds.bounds {
			new_bound_set = new_bound_set.with_bound(b);
		}
		return new_bound_set.derive_implied_bounds(type_solver)?;
	}

	pub fn derive_implied_bounds(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		// As bound sets are constructed and grown during inference, it is possible that new bounds can be inferred
		// based on the assertions of the original bounds. The process of incorporation identifies these new bounds
		// and adds them to the bound set.
		//
		// Incorporation can happen in two scenarios. One scenario is that the bound set contains complementary pairs
		// of bounds; this implies new constraint formulas, as specified in §18.3.1. The other scenario is that the
		// bound set contains a bound involving capture conversion; this implies new bounds and may imply new
		// constraint formulas, as specified in §18.3.2. In both scenarios, any new constraint formulas are reduced,
		// and any new bounds are added to the bound set. This may trigger further incorporation; ultimately, the set
		// will reach a fixed point and no further bounds can be inferred.
		//
		// If incorporation of a bound set has reached a fixed point, and the set does not contain the bound false,
		// then the bound set has the following properties:
		//
		// - For each combination of a proper lower bound L and a proper upper bound U of an inference variable, L <: U.
		//
		// - If every inference variable mentioned by a bound has an instantiation, the bound is satisfied by the
		//   corresponding substitution.
		//
		// - Given a dependency α = β, every bound of α matches a bound of β, and vice versa.
		//
		// - Given a dependency α <: β, every lower bound of α is a lower bound of β, and every upper bound of β is an
		//   upper bound of α.
		let mut new_constraints_set: ConstraintFormulaSet = ConstraintFormulaSet::empty();
		// SECTION Complementary Pairs of Bounds
		// (In this section, S and T are inference variables or types, and U is a proper type. For conciseness, a bound
		// of the form α = T may also match a bound of the form T = α.)
		//
		// When a bound set contains a pair of bounds that match one of the following rules, a new constraint formula
		// is implied:
		//
		// - α = S and α = T imply ‹S = T›
		new_constraints_set = self.for_each_pair_same_as(|a, b, current_constraint_set| {
			if self.are_same_type_inference(&a.get_s(), &b.get_s()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&a.get_t(), &b.get_t()));
			}
			if self.are_same_type_inference(&a.get_s(), &b.get_t()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&a.get_s(), &b.get_t()));
			}
			if self.are_same_type_inference(&a.get_t(), &b.get_s()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&a.get_t(), &b.get_s()));
			}
			if self.are_same_type_inference(&a.get_t(), &b.get_t()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&a.get_s(), &b.get_s()));
			}
			return current_constraint_set;
		}, new_constraints_set);
		// - α = S and α <: T imply ‹S <: T›
		new_constraints_set = self.for_each_pair_same_and_subtype(|a, b, current_constraint_set| {
			if self.are_same_type_inference(&a.get_s(), &b.get_s()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &a.get_t(), &b.get_t()));
			}
			if self.are_same_type_inference(&a.get_t(), &b.get_s()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &a.get_s(), &b.get_t()));
			}
			return current_constraint_set;
		}, new_constraints_set);
		// - α = S and T <: α imply ‹T <: S›
		new_constraints_set = self.for_each_pair_same_and_subtype(|a, b, current_constraint_set| {
			if self.are_same_type_inference(&a.get_s(), &b.get_t()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &b.get_s(), &a.get_t()));
			}
			if self.are_same_type_inference(&a.get_t(), &b.get_t()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &b.get_s(), &a.get_s()));
			}
			return current_constraint_set;
		}, new_constraints_set);
		// - S <: α and α <: T imply ‹S <: T›
		new_constraints_set = self.for_each_pair_subtype_and_subtype(|a, b, current_constraint_set| {
			if self.are_same_type_inference(&a.get_t(), &b.get_s()) {
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &b.get_s(), &a.get_t()));
			}
			return current_constraint_set;
		}, new_constraints_set);
		// - α = U and S = T imply ‹S[α:=U] = T[α:=U]›
		new_constraints_set = self.for_each_pair_same_as(|a, b, current_constraint_set| {
			if a.get_s().is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&a.get_t())? {
				let alpha: InferenceVariable = a.get_s() as InferenceVariable;
				let U: ResolvedType = a.get_t();
				let S: ResolvedType = b.get_s();
				let T: ResolvedType = b.get_t();
				let sub: Substitution = Substitution::empty().with_pair(&alpha.get_type_parameter_declaration()?, U);
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&sub.apply(S), &sub.apply(T)));
			}
			if a.get_t().is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&a.get_s())? {
				let alpha: InferenceVariable = a.get_t() as InferenceVariable;
				let U: ResolvedType = a.get_s();
				let S: ResolvedType = b.get_s();
				let T: ResolvedType = b.get_t();
				let sub: Substitution = Substitution::empty().with_pair(&alpha.get_type_parameter_declaration()?, U);
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&sub.apply(S), &sub.apply(T)));
			}
			if b.get_s().is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&b.get_t())? {
				let alpha: InferenceVariable = b.get_s() as InferenceVariable;
				let U: ResolvedType = b.get_t();
				let S: ResolvedType = a.get_s();
				let T: ResolvedType = a.get_t();
				let sub: Substitution = Substitution::empty().with_pair(&alpha.get_type_parameter_declaration()?, U);
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&sub.apply(S), &sub.apply(T)));
			}
			if b.get_t().is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&b.get_s())? {
				let alpha: InferenceVariable = b.get_t() as InferenceVariable;
				let U: ResolvedType = b.get_s();
				let S: ResolvedType = a.get_s();
				let T: ResolvedType = a.get_t();
				let sub: Substitution = Substitution::empty().with_pair(&alpha.get_type_parameter_declaration()?, U);
				current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(&sub.apply(S), &sub.apply(T)));
			}
			return current_constraint_set;
		}, new_constraints_set);
		// - α = U and S <: T imply ‹S[α:=U] <: T[α:=U]›
		new_constraints_set = self.for_each_pair_same_and_subtype(|a, b, current_constraint_set| {
			if a.get_s().is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&a.get_t())? {
				let alpha: InferenceVariable = a.get_s() as InferenceVariable;
				let U: ResolvedType = a.get_t();
				let S: ResolvedType = b.get_s();
				let T: ResolvedType = b.get_t();
				let sub: Substitution = Substitution::empty().with_pair(&alpha.get_type_parameter_declaration()?, U);
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &sub.apply(S), &sub.apply(T)));
			}
			if a.get_t().is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&a.get_s())? {
				let alpha: InferenceVariable = a.get_t() as InferenceVariable;
				let U: ResolvedType = a.get_s();
				let S: ResolvedType = b.get_s();
				let T: ResolvedType = b.get_t();
				let sub: Substitution = Substitution::empty().with_pair(&alpha.get_type_parameter_declaration()?, U);
				current_constraint_set = current_constraint_set.with_constraint(TypeSubtypeOfType::new(type_solver, &sub.apply(S), &sub.apply(T)));
			}
			return current_constraint_set;
		}, new_constraints_set);
		// When a bound set contains a pair of bounds α <: S and α <: T, and there exists a supertype of S of the
		// form G<S1, ..., Sn> and a supertype of T of the form G<T1, ..., Tn> (for some generic class or interface, G),
		// then for all i (1 ≤ i ≤ n), if Si and Ti are types (not wildcards), the constraint formula ‹Si = Ti› is
		// implied.
		new_constraints_set = self.for_each_pair_subtype_and_subtype(|a, b, current_constraint_set| {
			if a.get_s().is_inference_variable() && b.get_s().is_inference_variable() {
				if a.get_t().is_reference_type() && b.get_t().is_reference_type() {
					let S: ResolvedReferenceType = a.get_t().as_reference_type()?;
					let T: ResolvedReferenceType = b.get_t().as_reference_type()?;
					let pairs: List = self.find_pairs_of_common_ancestors(S, T);
					for pair in pairs {
						for i in 0..Math::min(&pair.a.type_parameters_values().size(), &pair.b.type_parameters_values().size()) {
							let si: ResolvedType = pair.a.type_parameters_values().get(i);
							let ti: ResolvedType = pair.b.type_parameters_values().get(i);
							if !si.is_wildcard() && !ti.is_wildcard() {
								current_constraint_set = current_constraint_set.with_constraint(TypeSameAsType::new(si, ti));
							}
						}
					}
				}
			}
			return current_constraint_set;
		}, new_constraints_set);
		for b in self.bounds.stream().filter(|b| java::lang::instance_of::<CapturesBound>(b)).collect(&Collectors::toList()) {
			let captures_bound: CapturesBound = b as CapturesBound;
			return Err(UnsupportedOperationException::new());
		// Let P1, ..., Pn represent the type parameters of G and let B1, ..., Bn represent the bounds of these type
		// parameters. Let θ represent the substitution [P1:=α1, ..., Pn:=αn]. Let R be a type that is not an
		// inference
		// variable (but is not necessarily a proper type).
		//
		// A set of bounds on α1, ..., αn is implied, constructed from the declared bounds of P1, ..., Pn as
		// specified
		// in §18.1.3.
		//
		// In addition, for all i (1 ≤ i ≤ n):
		//
		// - If Ai is not a wildcard, then the bound αi = Ai is implied.
		//
		// - If Ai is a wildcard of the form ?:
		//
		//   - αi = R implies the bound false
		//
		//   - αi <: R implies the constraint formula ‹Bi θ <: R›
		//
		//   - R <: αi implies the bound false
		//
		// - If Ai is a wildcard of the form ? extends T:
		//
		//   - αi = R implies the bound false
		//
		//   - If Bi is Object, then αi <: R implies the constraint formula ‹T <: R›
		//
		//   - If T is Object, then αi <: R implies the constraint formula ‹Bi θ <: R›
		//
		//   - R <: αi implies the bound false
		//
		// - If Ai is a wildcard of the form ? super T:
		//
		//   - αi = R implies the bound false
		//
		//   - αi <: R implies the constraint formula ‹Bi θ <: R›
		//
		//   - R <: αi implies the constraint formula ‹R <: T›
		}
		if new_constraints_set.is_empty() {
			return self;
		} else {
			let new_bounds: BoundSet = new_constraints_set.reduce(type_solver);
			if new_bounds.is_empty() {
				return self;
			}
			return self.incorporate(new_bounds, type_solver)?;
		}
	}

	pub fn contains_false(&self) -> bool {
		return self.bounds.stream().anyMatch(|it| java::lang::instance_of::<FalseBound>(it));
	}

	fn all_inference_variables(&self) -> java::util::Set {
		let variables: Set = HashSet::new();
		for b in self.bounds {
			variables.addAll(&b.used_inference_variables());
		}
		return variables;
	}

	fn has_instantiation_for(&self, v: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool {
		for b in self.bounds {
			if b.is_an_instantiation_for(v) {
				return true;
			}
		}
		return false;
	}

	fn get_instantiation_for(&self, v: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation::Instantiation {
		for b in self.bounds {
			if b.is_an_instantiation_for(v) {
				return b.is_an_instantiation().get();
			}
		}
		return Err(IllegalArgumentException::new());
	}

	fn there_is_some_j_such_thatβequal_alpha_j(&self, alphas: &java::util::Set, beta: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool {
		for alpha_j in alphas {
			for b in self.bounds {
				if java::lang::instance_of::<SameAsBound>(b) {
					let same_as_bound: SameAsBound = b as SameAsBound;
					if same_as_bound.get_s().equals(alpha_j) && same_as_bound.get_t().equals(beta) {
						return true;
					}
					if same_as_bound.get_t().equals(alpha_j) && same_as_bound.get_s().equals(beta) {
						return true;
					}
				}
			}
		}
		return false;
	}

	fn build_all_subsets_of_size<T>(&self, all_elements: &java::util::Set, desired_size: i32) -> java::util::List {
		if desired_size == all_elements.size() {
			return Arrays::asList(all_elements);
		} else {
			let res: List = LinkedList::new();
			for element in all_elements {
				let subset: Set = self.all_but_one(all_elements, element);
				res.addAll(&self.build_all_subsets_of_size(subset, desired_size));
			}
			return res;
		}
	}

	fn all_but_one<T>(&self, elements: &java::util::Set, element: T) -> java::util::Set {
		let set: Set = HashSet::new(elements);
		set.remove(element);
		return set;
	}

	/// there exists no non-empty proper subset of { α1, ..., αn } with this property.
	fn smallest_set_with_property(&self, uninstantiated_variables: &java::util::Set, dependencies: &java::util::List) -> java::util::Optional {
		{
			let mut i: i32 = 1;
			while i <= uninstantiated_variables.size() {
				for a_sub_set in self.build_all_subsets_of_size(uninstantiated_variables, i) {
					if self.has_property(a_sub_set, dependencies) {
						return Optional::of(a_sub_set);
					}
				}
				i += 1;
			}
		}
		return Optional::empty();
	}

	/// if αi depends on the resolution of a variable β, then either β has an instantiation
	/// or there is some j such that β = αj
	/// @return
	fn has_property(&self, alphas: &java::util::Set, dependencies: &java::util::List) -> bool {
		for alpha_i in alphas {
			for beta in dependencies.stream().filter(|d| d.depending.equals(alpha_i)).filter(|d| !d.is_reflexive()).map(|d| d.dependedOn).collect(&Collectors::toList()) {
				if !self.has_instantiation_for(beta) && !self.there_is_some_j_such_thatβequal_alpha_j(alphas, beta) {
					return false;
				}
			}
		}
		return true;
	}

	/// Examines the bounds on an inference variable and determines an instantiation that is compatible with those
	/// bounds. It also decides the order in which interdependent inference variables are to be resolved.
	pub fn perform_resolution(&self, variables_to_resolve: &java::util::List, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> java::util::Optional {
		if self.contains_false() {
			return Optional::empty();
		}
		let dependencies: List = LinkedList::new();
		for b in self.bounds {
			if java::lang::instance_of::<CapturesBound>(b) {
				return Err(UnsupportedOperationException::new());
			}
		}
		for b in self.bounds {
			if java::lang::instance_of::<CapturesBound>(b) {
				return Err(UnsupportedOperationException::new());
			}
		}
		for i in 0..dependencies.size() {
			let di: VariableDependency = dependencies.get(i);
			for j in i + 1..dependencies.size() {
				let dj: VariableDependency = dependencies.get(j);
				if di.dependedOn.equals(dj.depending) {
					dependencies.add(VariableDependency::new(&di.get_depending(), &dj.get_depended_on()));
				}
			}
		}
		for v in self.all_inference_variables() {
			dependencies.add(VariableDependency::new(v, v));
		}
		// Given a set of inference variables to resolve, let V be the union of this set and all variables upon which
		// the resolution of at least one variable in this set depends.
		let V: Set = HashSet::new();
		V.addAll(variables_to_resolve);
		for dependency in dependencies {
			if variables_to_resolve.contains(dependency.depending) {
				V.add(dependency.dependedOn);
			}
		}
		// If every variable in V has an instantiation, then resolution succeeds and this procedure terminates.
		let mut ok: bool = true;
		for v in V {
			if !self.has_instantiation_for(v) {
				ok = false;
			}
		}
		if ok {
			let mut instantiation_set: InstantiationSet = InstantiationSet::empty();
			for v in V {
				instantiation_set = instantiation_set.with_instantiation(&self.get_instantiation_for(v)?);
			}
			return Optional::of(instantiation_set);
		}
		// Otherwise, let { α1, ..., αn } be a non-empty subset of uninstantiated variables in V such that i)
		// for all i (1 ≤ i ≤ n), if αi depends on the resolution of a variable β, then either β has an instantiation
		// or there is some j such that β = αj; and ii) there exists no non-empty proper subset of { α1, ..., αn }
		// with this property.
		let uninstantiated_portion_of_v: Set = HashSet::new();
		for v in V {
			if !self.has_instantiation_for(v) {
				uninstantiated_portion_of_v.add(v);
			}
		}
		for alphas in self.all_sets_with_property(uninstantiated_portion_of_v, dependencies) {
			// Resolution proceeds by generating an instantiation for each of α1, ..., αn based on the
			// bounds in the bound set:
			let has_some_capture_for_alphas: bool = alphas.stream().anyMatch(|alpha_i| self.appear_in_left_part_of_capture(alpha_i));
			if !has_some_capture_for_alphas {
				let mut new_bounds: BoundSet = BoundSet::empty();
				for alpha_i in alphas {
					let proper_lower_bounds: Set = self.bounds.stream().filter(|b| b.is_proper_lower_bound_for(alpha_i).isPresent()).map(|b| b.is_proper_lower_bound_for(alpha_i).get().get_proper_type()).collect(&Collectors::toSet());
					let mut Ti: ResolvedType = null;
					if proper_lower_bounds.size() > 0 {
						Ti = crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::least_upper_bound(proper_lower_bounds);
					}
					//   - Otherwise, if the bound set contains throws αi, and the proper upper bounds of αi are, at
					// most,
					//     Exception, Throwable, and Object, then Ti = RuntimeException.
					let throws_bound: bool = self.bounds.stream().anyMatch(|b| b.is_throws_bound_on(alpha_i));
					if Ti == null && throws_bound && self.proper_upper_bounds_are_at_most_exception_throwable_and_object(alpha_i)? {
						Ti = ReferenceTypeImpl::new(&type_solver.solve_type(crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::JAVA_LANG_RUNTIME_EXCEPTION)?);
					}
					if Ti == null {
						let proper_upper_bounds: Set = self.bounds.stream().filter(|b| b.is_proper_upper_bound_for(alpha_i).isPresent()).map(|b| b.is_proper_upper_bound_for(alpha_i).get().get_proper_type()).collect(&Collectors::toSet());
						if proper_upper_bounds.size() == 0 {
							return Err(IllegalStateException::new());
						}
						Ti = crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::glb(proper_upper_bounds)?;
					}
					new_bounds = new_bounds.with_bound(SameAsBound::new(alpha_i, Ti));
				}
				//   The bounds α1 = T1, ..., αn = Tn are incorporated with the current bound set.
				let incorporated_bound_set: BoundSet = self.incorporate(new_bounds, type_solver)?;
				if !incorporated_bound_set.contains_false() {
					return incorporated_bound_set.perform_resolution(variables_to_resolve, type_solver)?;
				}
				return Err(UnsupportedOperationException::new());
			} else // - If the bound set contains a bound of the form G<..., αi, ...> = capture(G<...>) for some i (1 ≤ i ≤ n),
			// or;
			{
				return Err(UnsupportedOperationException::new());
			}
		}
		return Optional::empty();
	}

	fn all_possible_sets_with_property(&self, all_elements: &java::util::Set, dependencies: &java::util::List) -> java::util::Set {
		let result: Set = HashSet::new();
		{
			let mut i: i32 = 1;
			while i <= all_elements.size() {
				for a_sub_set in self.build_all_subsets_of_size(all_elements, i) {
					if self.has_property(a_sub_set, dependencies) {
						result.add(a_sub_set);
					}
				}
				i += 1;
			}
		}
		return result;
	}

	fn there_are_proper_subsets(&self, a_set: &java::util::Set, all_possible_sets: &java::util::Set) -> bool {
		for another_set in all_possible_sets {
			if !another_set.equals(a_set) {
				if self.is_the_first_a_proper_subset_of_the_second(another_set, a_set) {
					return true;
				}
			}
		}
		return false;
	}

	fn is_the_first_a_proper_subset_of_the_second(&self, subset: &java::util::Set, original_set: &java::util::Set) -> bool {
		return original_set.containsAll(subset) && original_set.size() > subset.size();
	}

	fn all_sets_with_property(&self, all_elements: &java::util::Set, dependencies: &java::util::List) -> java::util::Set {
		let all_possible_sets: Set = self.all_possible_sets_with_property(all_elements, dependencies);
		let selected: Set = HashSet::new();
		for a_set in all_possible_sets {
			if !self.there_are_proper_subsets(a_set, all_possible_sets) {
				selected.add(a_set);
			}
		}
		return selected;
	}

	fn proper_upper_bounds_are_at_most_exception_throwable_and_object(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	fn appear_in_left_part_of_capture(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool {
		for b in self.bounds {
			if java::lang::instance_of::<CapturesBound>(b) {
				let captures_bound: CapturesBound = b as CapturesBound;
				if captures_bound.get_inference_variables().contains(inference_variable) {
					return true;
				}
			}
		}
		return false;
	}

	pub fn get_proper_upper_bounds_for(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> java::util::List {
		return self.bounds.stream().filter(|b| b.is_proper_upper_bound_for(inference_variable).isPresent()).collect(&Collectors::toList());
	}
}

static JAVA_LANG_RUNTIME_EXCEPTION: java::lang::String = java::lang::class_of::<RuntimeException>().getCanonicalName();

static EMPTY: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet = BoundSet::new();

trait Processor<B1: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound, B2: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound, R> {
	fn process(&self, a: B1, b: B2, initial_value: R) -> R;
}

struct VariableDependency {
	depending: crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable,
	depended_on: crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable,
}

impl VariableDependency {
	pub fn new(depending: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable, depended_on: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::VariableDependency {
		let mut self_ = VariableDependency {
			depending: null,
			depended_on: null,
		};

		self_.depending = depending;
		self_.dependedOn = depended_on;
		self_
	}

	pub fn get_depending(&self) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable {
		return self.depending;
	}

	pub fn get_depended_on(&self) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable {
		return self.depended_on;
	}

	pub fn is_reflexive(&self) -> bool {
		return self.depended_on.equals(self.depending);
	}
}