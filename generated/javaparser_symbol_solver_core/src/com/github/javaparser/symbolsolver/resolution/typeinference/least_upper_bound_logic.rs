use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::null_type::NullType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard;
use javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType;
use javaparser_core::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::Builder;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
// use com::google::common::collect::Lists;  // no such package in this run
// use com::google::common::collect::Multimap;  // no such package in this run
// use com::google::common::collect::Multimaps;  // no such package in this run
// use com::google::common::collect::Sets;  // no such package in this run
use java::util;
use java::util::stream::Collectors;

pub struct LeastUpperBoundLogic {
	lub_cache: java::util::Set = HashSet::new(),
}

impl LeastUpperBoundLogic {
	pub fn of() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::LeastUpperBoundLogic {
		return LeastUpperBoundLogic::new();
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::LeastUpperBoundLogic {
		let mut self_ = LeastUpperBoundLogic {
			..
		};
		self_
	}

	/// See JLS 4.10.4. Least Upper Bound.
	pub fn lub(&self, types: &java::util::Set) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if types.isEmpty() {
			return Err(IllegalArgumentException::new());
		}
		// If there is only one type then the lub is the type itself
		if types.size() == 1 {
			return types.iterator().next();
		}
		// The direct supertypes of the null type are all reference types other than the null type itself.
		// One way to handle this case is to remove the type null from the list of types.
		// Provides the concret type of Lazy type if needed
		let resolved_types: Set = types.stream().filter(|r#type| !(java::lang::instance_of::<NullType>(r#type))).map(|r#type| self.concrete_type(r#type)).collect(&Collectors::toSet());
		// reduces the set in the presence of enumeration type because members are
		// not equal and they do not have an explicit super type.
		// So we only keep one enumeration for all the members of an enumeration
		self.filter_enum_type(resolved_types);
		if resolved_types.size() == 1 {
			return resolved_types.stream().findFirst().get();
		}
		// can we have primitive types?
		//
		// Otherwise:
		//
		// For each Ui (1 ≤ i ≤ k):
		//
		// Let ST(Ui) be the set of supertypes of Ui.
		let supertypes: List = self.supertypes(resolved_types);
		//
		// Let EST(Ui), the set of erased supertypes of Ui, be:
		//
		// EST(Ui) = { |W| | W in ST(Ui) } where |W| is the erasure of W.
		//
		// The reason for computing the set of erased supertypes is to deal with situations where the set of types
		// includes several distinct parameterizations of a generic type.
		//
		// For example, given List<String> and List<Object>, simply intersecting the sets ST(List<String>) = {
		// List<String>, Collection<String>, Object } and ST(List<Object>) = { List<Object>, Collection<Object>, Object
		// } would yield a set { Object }, and we would have lost track of the fact that the upper bound can safely be
		// assumed to be a List.
		//
		// In contrast, intersecting EST(List<String>) = { List, Collection, Object } and EST(List<Object>) = { List,
		// Collection, Object } yields { List, Collection, Object }, which will eventually enable us to produce
		// List<?>.
		//
		let erased_supertypes: List = self.erased(supertypes);
		// Let EC, the erased candidate set for U1 ... Uk, be the intersection of all the sets EST(Ui) (1 ≤ i ≤ k).
		//
		let erased_candidates: List = self.intersection(erased_supertypes);
		// Let MEC, the minimal erased candidate set for U1 ... Uk, be:
		//
		// MEC = { V | V in EC, and for all W ≠ V in EC, it is not the case that W <: V }
		//
		// Because we are seeking to infer more precise types, we wish to filter out any candidates that are supertypes
		// of other candidates.
		// This is what computing MEC accomplishes.
		// In our running example, we had EC = { List, Collection, Object }, so MEC = { List }.
		let minimal_erased_candidates: List = self.minimal_candidates(erased_candidates);
		if minimal_erased_candidates.isEmpty() {
			unimplemented!();
		}
		// The next step is to recover type arguments for the erased types in MEC.
		//
		// For any element G of MEC that is a generic type:
		//
		// Let the "relevant" parameterizations of G, Relevant(G), be:
		//
		// Relevant(G) = { V | 1 ≤ i ≤ k: V in ST(Ui) and V = G<...> }
		//
		// In our running example, the only generic element of MEC is List, and Relevant(List) = { List<String>,
		// List<Object> }.
		let relevant_parameterizations: Multimap<ResolvedType, ResolvedType> = self.relevant_parameterizations(minimal_erased_candidates, supertypes);
		// We will now seek to find a type argument for List that contains (§4.5.1) both String and Object.
		//
		// This is done by means of the least containing parameterization (lcp) operation defined below.
		// The first line defines lcp() on a set, such as Relevant(List), as an operation on a list of the elements of
		// the set.
		// The next line defines the operation on such lists, as a pairwise reduction on the elements of the list.
		// The third line is the definition of lcp() on pairs of parameterized types,
		// which in turn relies on the notion of least containing type argument (lcta).
		// lcta() is defined for all possible cases.
		//
		// Let the "candidate" parameterization of G, Candidate(G), be the most specific parameterization of the
		// generic type G that contains all the relevant parameterizations of G:
		//
		// Candidate(G) = lcp(Relevant(G))
		//
		// where lcp(), the least containing invocation, is:
		//
		// lcp(S) = lcp(e1, ..., en) where ei (1 ≤ i ≤ n) in S
		//
		// lcp(e1, ..., en) = lcp(lcp(e1, e2), e3, ..., en)
		//
		// lcp(G<X1, ..., Xn>, G<Y1, ..., Yn>) = G<lcta(X1, Y1), ..., lcta(Xn, Yn)>
		//
		// lcp(G<X1, ..., Xn>) = G<lcta(X1), ..., lcta(Xn)>
		//
		// and where lcta(), the least containing type argument, is: (assuming U and V are types)
		//
		// lcta(U, V) = U if U = V, otherwise ? extends lub(U, V)
		//
		// lcta(U, ? extends V) = ? extends lub(U, V)
		//
		// lcta(U, ? super V) = ? super glb(U, V)
		//
		// lcta(? extends U, ? extends V) = ? extends lub(U, V)
		//
		// lcta(? extends U, ? super V) = U if U = V, otherwise ?
		//
		// lcta(? super U, ? super V) = ? super glb(U, V)
		//
		// lcta(U) = ? if U's upper bound is Object, otherwise ? extends lub(U,Object)
		//
		// and where glb() is as defined in §5.1.10.
		//
		// Let lub(U1 ... Uk) be:
		//
		// Best(W1) & ... & Best(Wr)
		//
		// where Wi (1 ≤ i ≤ r) are the elements of MEC, the minimal erased candidate set of U1 ... Uk;
		//
		// and where, if any of these elements are generic, we use the candidate parameterization (so as to recover
		// type arguments):
		//
		// Best(X) = Candidate(X) if X is generic; X otherwise.
		//
		// Strictly speaking, this lub() function only approximates a least upper bound.
		// Formally, there may exist some other type T such that all of U1 ... Uk are subtypes of T and T is a subtype
		// of lub(U1, ..., Uk).
		// However, a compiler for the Java programming language must implement lub() as specified above.
		//
		let erased_best: ResolvedType = self.best(minimal_erased_candidates);
		// It is possible that the lub() function yields an infinite type.
		// This is permissible, and a compiler for the Java programming language must recognize such situations and
		// represent them appropriately using cyclic data structures.
		//
		// The possibility of an infinite type stems from the recursive calls to lub().
		// Readers familiar with recursive types should note that an infinite type is not the same as a recursive type.
		let erased_type_parameterizations: Collection = relevant_parameterizations.get(erased_best);
		if erased_type_parameterizations != null && !erased_type_parameterizations.contains(erased_best) {
			let searched_types: Set = HashSet::new(resolved_types);
			// we interrupt calculation and use the erasure of the parameterized type instead
			if !self.lub_cache.contains(searched_types) {
				self.lub_cache.add(searched_types);
				return self.least_containing_parameterization(ArrayList::new(erased_type_parameterizations));
			}
		}
		return erased_best;
	}

	/*
	     * Provides concrete type of Lazy type
	     */
	fn concrete_type(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return if java::lang::instance_of::<LazyType>(r#type) { java::lang::class_of::<LazyType>().cast(r#type).get_type() } else { r#type };
	}

	/*
	     * Check the type declaration if it is an enum
	     */
	fn is_enum(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return r#type.is_reference_type() && r#type.as_reference_type()?.get_type_declaration().get().is_enum();
	}

	/*
	     * Keep only one enum reference type per enum declaration
	     */
	fn filter_enum_type(&self, resolved_types: &java::util::Set) /* thrown(java.lang.UnsupportedOperationException) */ {
		let enum_types: Map = HashMap::new();
		let erased_enum_types: List = ArrayList::new();
		for r#type in resolved_types {
			if self.is_enum(r#type)? {
				// enum qualified name i.e. java.math.RoundingMode
				let qn: String = r#type.as_reference_type()?.get_type_declaration().get().as_enum()?.get_qualified_name();
				// Save the first occurrence and mark the others so they can be deleted
				let returned_type: ResolvedType = enum_types.putIfAbsent(qn, r#type);
				if returned_type != null {
					erased_enum_types.add(r#type);
				}
			}
		}
		resolved_types.removeAll(erased_enum_types);
	}

	fn supertypes(&self, types: &java::util::Set) -> java::util::List {
		return types.stream().map(|r#type| self.supertypes(r#type).stream().collect(&Collectors::toCollection(LinkedHashSet::new))).collect(&Collectors::toList());
	}

	fn supertypes(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> java::util::Set {
		// How to deal with other types like for example type variable?
		if r#type.is_type_variable() {
			return self.supertypes(&r#type.as_type_variable()?.erasure());
		}
		return if r#type.is_reference_type() { self.supertypes(&r#type.as_reference_type()?) } else { LinkedHashSet::new() };
	}

	fn supertypes(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> java::util::Set {
		let supertypes: Set = LinkedHashSet::new();
		supertypes.add(r#type);
		supertypes.addAll(&r#type.get_all_ancestors());
		return supertypes;
	}

	fn erased(&self, type_sets: &java::util::List) -> java::util::List {
		return type_sets.stream().map(|set| set.stream().map(ResolvedType::erasure).collect(&Collectors::toCollection(LinkedHashSet::new))).collect(&Collectors::toList());
	}

	fn intersection(&self, supertypes: &java::util::List) -> java::util::List {
		return ArrayList::new(&supertypes.stream().reduce(&self.union(supertypes), Sets::intersection));
	}

	fn union(&self, supertypes: &java::util::List) -> java::util::Set {
		return supertypes.stream().flatMap(Collection::stream).collect(&Collectors::toCollection(LinkedHashSet::new));
	}

	/// Let MEC, the minimal erased candidate set for U1 ... Uk, be:
	/// MEC = { V | V in EC, and for all W != V in EC, it is not the case that W <: V }
	/// @param erasedCandidates
	/// @return
	fn minimal_candidates(&self, erased_candidates: &java::util::List) -> java::util::List {
		let results: List = ArrayList::new();
		for v in erased_candidates {
			if erased_candidates.stream().noneMatch(|w| !w.equals(v) && v.is_assignable_by(w)) {
				results.add(v);
			}
		}
		return results;
	}

	/// For any element G of MEC that is a generic type, let the "relevant" parameterizations of G, Relevant(G), be:
	/// Relevant(G) = { V | 1 ≤ i ≤ k: V in ST(Ui) and V = G<...> }
	/// @param minimalErasedCandidates MEC
	/// @param supertypes
	/// @return the set of known parameterizations for each generic type G of MEC
	fn relevant_parameterizations(&self, minimal_erased_candidates: &java::util::List, supertypes: &java::util::List) -> /* Java */ Multimap<ResolvedType, ResolvedType> {
		let result: Multimap<ResolvedType, ResolvedType> = Multimaps.new_set_multimap(HashMap::new(), LinkedHashSet::new);
		for supertypes_set in supertypes {
			for supertype in supertypes_set {
				let erased_supertype: ResolvedType = supertype.erasure();
				if minimal_erased_candidates.contains(erased_supertype) {
					result.put(erased_supertype, supertype);
				}
			}
		}
		return result;
	}

	fn best(&self, minimal_candidates: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		Collections::sort(minimal_candidates, |t1, t2| {
			// Sort minimal candidates by name with classes before interfaces, to guarantee always the same type is
			// returned when approximated.
			let t1_symbol: ResolvedReferenceTypeDeclaration = t1.as_reference_type()?.get_type_declaration().get();
			let t2_symbol: ResolvedReferenceTypeDeclaration = t2.as_reference_type()?.get_type_declaration().get();
			if t1_symbol.is_interface() && t2_symbol.is_interface() {
				return t1_symbol.get_qualified_name().compareTo(&t2_symbol.get_qualified_name());
			}
			if t1_symbol.is_interface() {
				return 1;
			}
			if t2_symbol.is_interface() {
				return -1;
			}
			return t1_symbol.get_qualified_name().compareTo(&t2_symbol.get_qualified_name());
		});
		return minimal_candidates.get(0);
	}

	/*
	     * Let the "candidate" parameterization of G, Candidate(G), be the most specific parameterization of the generic
	     * type G that contains all * the relevant parameterizations of G:
	     * Candidate(G) = lcp(Relevant(G)),
	     * where lcp(), the least containing invocation, is:
	     * lcp(S) = lcp(e1, ..., en) where ei (1 ≤ i ≤ n) in S
	     * lcp(e1, ..., en) = lcp(lcp(e1, e2), e3, ..., en)
	     */
	fn least_containing_parameterization(&self, types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if types.size() == 1 {
			return types.get(0);
		}
		let type1: ResolvedType = types.get(0);
		let type2: ResolvedType = types.get(1);
		let reduction: ResolvedType = self.least_containing_type_argument(type1, type2);
		let reduced_list: List = Lists.new_array_list(reduction);
		reduced_list.addAll(&types.subList(2, &types.size()));
		return self.least_containing_parameterization(reduced_list);
	}

	/*
	     * lcp(G<X1, ..., Xn>, G<Y1, ..., Yn>) = G<lcta(X1, Y1), ..., lcta(Xn, Yn)>
	     * lcp(G<X1, ..., Xn>) = G<lcta(X1), ..., lcta(Xn)>
	     */
	fn least_containing_type_argument(&self, type1: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type2: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let substitution1: TypeSubstitution = self.substitution(&type1.as_reference_type()?.get_type_parameters_map());
		let substitution2: TypeSubstitution = self.substitution(&type2.as_reference_type()?.get_type_parameters_map());
		let type_substitution: TypeSubstitution = TypeSubstitution::empty();
		for type_decl in substitution1.type_parameter_declarations() {
			let mut subs1: ResolvedType = substitution1.substituted_type(type_decl);
			let mut subs2: ResolvedType = substitution2.substituted_type(type_decl);
			subs1 = if self.is_substituable(type_decl, subs1) && subs2.is_reference_type() { subs2 } else { subs1 };
			subs2 = if self.is_substituable(type_decl, subs2) && subs1.is_reference_type() { subs1 } else { subs2 };
			let new_type: ResolvedType = self.lcta(subs1, subs2);
			type_substitution.with_pair(type_decl, new_type);
		}
		return if type_substitution.is_empty() { self.lcta(type1, type2) } else { self.substitute_type(type1, type_substitution) };
	}

	/*
	     * In case where the {@code ResolvedType} is an unbounded type variable,
	     * then the type can be can substituted by other reference type. For example
	     * the result of lcta(List<String>, List<T>) should be in List<String>.
	     */
	fn is_substituable(&self, type_decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return r#type.is_type_variable() && (!type_decl.has_bound() || self.bounded_as_object(type_decl));
	}

	fn bounded_as_object(&self, type_decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> bool {
		let bounds: List = type_decl.get_bounds();
		return bounds.size() == 1 && bounds.get(0).get_type().equals(&type_decl.object());
	}

	fn substitute_type(&self, type1: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type_substitution: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::TypeSubstitution) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let type_parameters_map_builder: Builder = type1.as_reference_type()?.type_parameters_map().to_builder();
		for rtpd in type_substitution.typeParameterDeclarations {
			type_parameters_map_builder.set_value(rtpd, &type_substitution.substituted_type(rtpd));
		}
		return type1.as_reference_type()?.derive_type_parameters(&type_parameters_map_builder.build());
	}

	fn substitution(&self, pairs: &java::util::List) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::TypeSubstitution {
		let substitution: TypeSubstitution = TypeSubstitution::empty();
		pairs.stream().forEach(|pair| substitution.with_pair(pair.a, pair.b));
		return substitution;
	}

	/*
	     * the least containing type argument, is: (assuming U and V are types)
	     * lcta(U, V) = U if U = V, otherwise ? extends lub(U, V)
	     * lcta(U, ? extends V) = ? extends lub(U, V)
	     * lcta(U, ? super V) = ? super glb(U, V)
	     * lcta(? extends U, ? extends V) = ? extends lub(U, V)
	     * lcta(? extends U, ? super V) = U if U = V, otherwise ?
	     * lcta(? super U, ? super V) = ? super glb(U, V)
	     * lcta(U) = ? if U's upper bound is Object, otherwise ? extends lub(U,Object)
	     * and where glb() is as defined in §5.1.10.
	     */
	fn lcta(&self, type1: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type2: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let is_wildcard1: bool = type1.is_wildcard();
		let is_wildcard2: bool = type2.is_wildcard();
		let mut result: ResolvedType;
		if type1.equals(type2) {
			// lcta(U, V) = U if U = V
			result = type1;
		} else if is_wildcard1 && is_wildcard2 {
			result = self.lcta_both_wildcards(&type1.as_wildcard()?, &type2.as_wildcard()?);
		} else if is_wildcard1 ^ is_wildcard2 {
			let raw_type: ResolvedType = if is_wildcard1 { type2 } else { type1 };
			let wildcard_type: ResolvedWildcard = (if is_wildcard1 { type1 } else { type2 }) as ResolvedWildcard;
			result = self.lcta_one_wildcard(raw_type, wildcard_type);
		} else {
			// otherwise lcta(U, V) = ? extends lub(U, V)
			result = self.lcta_no_wildcard(type1, type2);
		}
		return result;
	}

	/*
	     * lcta(U, V) = U if U = V, otherwise ? extends lub(U, V)
	     */
	fn lcta_no_wildcard(&self, type1: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type2: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let lub: ResolvedType = self.lub(&self.to_set(type1, type2))?;
		return self.bound(lub, javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends);
	}

	fn lcta_one_wildcard(&self, raw_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, wildcard_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if wildcard_type.is_upper_bounded() {
			let glb: ResolvedType = TypeHelper::glb(&self.to_set(raw_type, &wildcard_type.get_bounded_type()?))?;
			return self.bound(glb, javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Super);
		}
		let lub: ResolvedType = self.lub(&self.to_set(raw_type, &wildcard_type.get_bounded_type()?))?;
		return self.bound(lub, javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends);
	}

	fn lcta_both_wildcards(&self, type1: &javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard, type2: &javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		// lcta(? super U, ? super V) = ? super glb(U, V)
		if type1.is_upper_bounded() && type2.is_upper_bounded() {
			let glb: ResolvedType = TypeHelper::glb(&self.to_set(&type1.get_bounded_type()?, &type2.get_bounded_type()?))?;
			return self.bound(glb, javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Super);
		}
		// lcta(? extends U, ? extends V) = ? extends lub(U, V)
		if type1.is_lower_bounded() && type2.is_lower_bounded() {
			let lub: ResolvedType = self.lub(&self.to_set(&type1.get_bounded_type()?, &type2.get_bounded_type()?))?;
			return self.bound(lub, javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends);
		}
		// lcta(? extends U, ? super V) = U if U = V, otherwise ?
		if type1.get_bounded_type()?.equals(&type2.get_bounded_type()?) {
			return type1.get_bounded_type()?;
		}
		return javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::UNBOUNDED;
	}

	// Replace all type parameters in generic types with their bounds or Object if the type parameters are unbounded.
	/*
	     * Returns the corresponding wildcard type or Object if we want to build a wildcard type like {@code ? extends
	     * Object}
	     */
	fn bound(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, bound_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if r#type != null && r#type.is_reference_type() && r#type.as_reference_type()?.is_java_lang_object() {
			return r#type;
		}
		return if bound_type.equals(javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends) { ResolvedWildcard::extends_bound(r#type) } else { ResolvedWildcard::super_bound(r#type) };
	}

	fn to_set(&self, resolved_types: &[javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType]) -> java::util::Set {
		return HashSet::new(&Arrays::asList(resolved_types));
	}
}

/*
     * This is a data container that maps typeParameterDeclarations with resolvedTypes
     */
struct TypeSubstitution {
	type_parameter_declarations: java::util::List,
	types: java::util::List,
}

impl TypeSubstitution {
	pub fn empty() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::TypeSubstitution {
		return TypeSubstitution::new();
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::TypeSubstitution {
		let mut self_ = TypeSubstitution {
			type_parameter_declarations: null,
			types: null,
		};

		self_.typeParameterDeclarations = LinkedList::new();
		self_.types = LinkedList::new();
		self_
	}

	pub fn is_empty(&self) -> bool {
		return self == crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::EMPTY;
	}

	pub fn with_pair(&self, type_parameter_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) {
		self.typeParameterDeclarations.add(type_parameter_declaration);
		self.types.add(r#type);
	}

	pub fn type_parameter_declarations(&self) -> java::util::List {
		return self.type_parameter_declarations;
	}

	pub fn substituted_type(&self, type_decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let index: i32 = self.type_parameter_declarations.indexOf(type_decl);
		return if index > -1 { self.types.get(index) } else { type_decl.object() };
	}
}

static EMPTY: crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::TypeSubstitution = TypeSubstitution::new();