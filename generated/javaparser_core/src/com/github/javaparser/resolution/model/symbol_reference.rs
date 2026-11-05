use crate::com::github::javaparser::quality::nullable::Nullable;
use crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration;
use java::util::Optional;

/// A reference to a symbol. It can solved or not solved. If solved the corresponding
/// declaration will be provided.
/// @author Federico Tomassetti
pub struct SymbolReference<S: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration> {
	corresponding_declaration: S,
}

impl<S: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration> SymbolReference {
	/// Create a solve reference to the given symbol.
	pub fn solved<S: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration, S2: S>(symbol_declaration: S2) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return SymbolReference::new(symbol_declaration);
	}

	/// Create a reference for an unsolved symbol.
	/// @return The created unsolved symbol reference.
	/// @param <S> The symbol reference type.
	pub fn unsolved<S: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration>() -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return SymbolReference::new(null);
	}

	/// Create an unsolved reference specifying the type of the value expected.
	/// @deprecated Consider using {@link #unsolved()} instead.
	pub fn unsolved<S: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration, S2: S>(clazz: &java::lang::Class) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved();
	}

	/// Adapt a {@link SymbolReference} into another {@link SymbolReference}.
	/// @param ref   The reference to be adapted.
	/// @param clazz The final type to be used.
	/// @return The adapted symbol reference.
	/// @param <I> The Symbol Reference before adapting.
	/// @param <O> The Symbol Reference after adapting.
	pub fn adapt<I: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration, O: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration>(r#ref: &crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference, clazz: &java::lang::Class) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let declaration: Optional = r#ref.get_declaration();
		if declaration.isPresent() {
			let symbol: I = declaration.get();
			if clazz.isInstance(symbol) {
				return crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::solved(&clazz.cast(symbol));
			}
		}
		return crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved();
	}

	fn new(corresponding_declaration: S) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let mut self_ = SymbolReference {
			corresponding_declaration: null,
		};

		self_.correspondingDeclaration = corresponding_declaration;
		self_
	}

	/// Get the declaration associated with the Symbol.
	/// @return an {@link Optional} with a present value if the symbol is solved, otherwise an empty {@link Optional}.
	pub fn get_declaration(&self) -> java::util::Optional {
		return Optional::ofNullable(self.corresponding_declaration);
	}

	/// The corresponding declaration. If not solve this throws UnsupportedOperationException.
	pub fn get_corresponding_declaration(&self) -> S {
		return self.get_declaration().orElseThrow(|| UnsolvedSymbolException::new("Corresponding declaration not available for unsolved symbol."));
	}

	/// Is the reference solved?
	pub fn is_solved(&self) -> bool {
		return self.get_declaration().isPresent();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "SymbolReference{" + self.corresponding_declaration + "}";
	}
}