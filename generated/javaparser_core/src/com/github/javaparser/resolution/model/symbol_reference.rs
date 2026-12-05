use crate::com::github::javaparser::resolution::model::*;
use java::lang::*;
use crate::com::github::javaparser::quality::nullable::Nullable;
use crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration;
use java::util::Optional;

/// A reference to a symbol. It can solved or not solved. If solved the corresponding
/// declaration will be provided.
/// @author Federico Tomassetti
pub struct SymbolReference<S: ResolvedDeclaration> {
	corresponding_declaration: S,
}

impl<S: ResolvedDeclaration> SymbolReference {
	/// Create a solve reference to the given symbol.
	pub fn solved<S: ResolvedDeclaration, S2: S>(symbol_declaration: S2) -> SymbolReference {
		return SymbolReference::new(symbol_declaration);
	}

	/// Create a reference for an unsolved symbol.
	/// @return The created unsolved symbol reference.
	/// @param <S> The symbol reference type.
	pub fn unsolved<S: ResolvedDeclaration>() -> SymbolReference {
		return SymbolReference::new(null);
	}

	/// Create an unsolved reference specifying the type of the value expected.
	/// @deprecated Consider using {@link #unsolved()} instead.
	pub fn unsolved<S: ResolvedDeclaration, S2: S>(clazz: &Class) -> SymbolReference {
		return SymbolReference::unsolved();
	}

	/// Adapt a {@link SymbolReference} into another {@link SymbolReference}.
	/// @param ref   The reference to be adapted.
	/// @param clazz The final type to be used.
	/// @return The adapted symbol reference.
	/// @param <I> The Symbol Reference before adapting.
	/// @param <O> The Symbol Reference after adapting.
	pub fn adapt<I: ResolvedDeclaration, O: ResolvedDeclaration>(r#ref: &SymbolReference, clazz: &Class) -> SymbolReference {
		let declaration: Optional = r#ref.get_declaration();
		if declaration.isPresent() {
			let symbol: I = declaration.get();
			if clazz.isInstance(symbol) {
				return SymbolReference::solved(&clazz.cast(symbol));
			}
		}
		return SymbolReference::unsolved();
	}

	fn new(corresponding_declaration: S) -> SymbolReference {
		let mut self_ = SymbolReference {
			corresponding_declaration: null,
		};

		self_.correspondingDeclaration = corresponding_declaration;
		self_
	}

	/// Get the declaration associated with the Symbol.
	/// @return an {@link Optional} with a present value if the symbol is solved, otherwise an empty {@link Optional}.
	pub fn get_declaration(&self) -> Optional {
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

	pub fn to_string(&self) -> String {
		return "SymbolReference{" + self.corresponding_declaration + "}";
	}
}