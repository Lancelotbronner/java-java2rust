import org.junit.jupiter.api.Test;

public class InnerClassTest {

	// D14/T12: member/local classes flatten to top-level `struct` + `impl`
	// (D-T12-1); the local class declaration statement prints nothing, so
	// `A::m` is `{}`. Cross-class field access (`x`) prints the bare name.
	@Test
	public void canConvertInnerClassesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int x = 1;
					class Inner {
						int m() { return x; }
					}
					static class Nested {
						int m() { return 1; }
					}
					void m() {
						class Local {
							int m() { return 2; }
						}
					}
				}
				""", """
				pub struct A {
					x: i32 = 1,
				}
				
				impl A {
					fn m(&self) {}
				}
				
				struct Inner;
				
				impl Inner {
					fn m(&self) -> i32 {
						return x;
					}
				}
				
				struct Nested;
				
				impl Nested {
					fn m(&self) -> i32 {
						return 1;
					}
				}
				
				struct Local;
				
				impl Local {
					fn m(&self) -> i32 {
						return 2;
					}
				}""");
	}

	// D14/T12: a single-abstract-method anonymous class (Runnable) prints as
	// a closure (D-T12-2); a non-SAM one (StringWriter) flattens to a
	// top-level `struct Anon;` + `impl Anon` with `Anon::new(…)`.
	@Test
	public void canConvertAnonymousClassToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void tmp() {
						Runnable r = new Runnable() {
							public void run() { System.out.println("run"); }
						};
						java.io.StringWriter w = new java.io.StringWriter(32) {
							void x() {}
						};
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn tmp(&self) {
						let r: Runnable = || {
							System::out.println("run");
						};
						let w: StringWriter = Anon::new(32);
					}
				}
				
				struct Anon;
				
				impl Anon {
					fn x(&self) {}
				}
				""");
	}

	// D14/T12: a non-SAM anonymous class with ctor args flattens to a
	// top-level `struct Anon;` + `impl Anon` instantiated as
	// `Anon::new(o)` (D-T12-2); `Object` maps to `()` (D-T12-3).
	@Test
	public void canConvertAnonClassWithCtorArgsToRust() {
		String java = """
			public class A {
				Object m(Object o) {
					return new Object(o) { public String toString() { return "anon"; } };
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self, o: &java::lang::Object) -> java::lang::Object {
					return Anon::new(o);
				}
			}
			
			struct Anon;
			
			impl Anon {
				pub fn to_string(&self) -> java::lang::String {
					return "anon";
				}
			}""";
		Java2Rust.assertConversion(java, expected);
	}

	// D14/T12 + D-PATH: a member reached through the type that declares it prints that
	// type’s registered path on its own; printing the scope as well spliced the crate
	// root into the middle of the path (`A::crate::B::crate::C::COUNT`, `A::crate::B::E::FIRST`).
	// D-CONST decides how far a *static*’s path goes: `N` and `COUNT` are plain statics, printed as
	// module-level `static`s beside the flattened structs, so their member path ends at the
	// module. A nested type or an enum variant stops short of the enclosing types instead (D-T12
	// flattening + D-PATH): `crate::E::First` is where `enum E { First, Second }` sits.
	@Test
	public void canPrintNestedTypeMembersByTheirPath() {
		Java2Rust.assertConversion(
			"""
				public class A {
					public static class B {
						public enum E { FIRST, SECOND }
						public static class C {
							public static int COUNT = 3;
						}
						public static int N = 1;
					}
					public void m(int k) {
						if (A.B.C.COUNT == 3) {}
						if (A.B.N == 1) {}
						if (A.B.E.FIRST == A.B.E.SECOND) {}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m(&self, k: i32) {
						if crate::COUNT == 3 {}
						if crate::N == 1 {}
						if crate::E::First == crate::E::Second {}
					}
				}
				
				pub struct B;
				
				pub static N: i32 = 1;
				
				pub enum E {
					First,
					Second
				}
				
				pub struct C;
				
				pub static COUNT: i32 = 3;
				""");
	}

	// D-T12 + D-PATH: a nested enum's variants are declared inside that enum, so a reference reached
	// through the qualified Java chain prints the enum's registered path plus the variant spelling
	// this run declared it with — `crate::Overflow::Wrap`, not the Java chain (`crate::Help::Column::Overflow::WRAP`
	// names a namespace flattening never emits and a variant that is not declared).
	@Test
	public void canReachANestedEnumVariantAtItsOwnEnum() {
		Java2Rust.assertConversion(
			"""
				public class Help {
					public static class Column {
						public enum Overflow { TRUNCATE, SPAN, WRAP }
						public static int width(Overflow o) {
							if (o == Column.Overflow.WRAP) { return 1; }
							return 0;
						}
					}
				}
				""", """
				pub struct Help;
				
				pub struct Column;
				
				impl Column {
					pub fn width(o: &crate::Overflow) -> i32 {
						if o == crate::Overflow::Wrap {
							return 1;
						}
						return 0;
					}
				}
				
				pub enum Overflow {
					Truncate,
					Span,
					Wrap
				}
				""");
	}

	// D-PATH: from another class the qualified chain still names the nested type where it is
	// printed — one spelling whatever the qualifier was, so the enum's own member and a stranger
	// class reach the same `crate::E::Second`.
	@Test
	public void canReachANestedTypeFromAnotherClassAtItsOwnPath() {
		Java2Rust.assertConversion(
			"""
				public class A {
					public enum E { FIRST, SECOND }
					public static class Box {
						public static int n(E e) {
							if (e == A.E.SECOND) { return 1; }
							return 0;
						}
					}
				}
				
				class Other {
					static int m() {
						if (A.E.FIRST == A.E.SECOND) { return 1; }
						return 0;
					}
				}
				""", """
				pub struct A;
				
				pub enum E {
					First,
					Second
				}
				
				pub struct Box;
				
				impl Box {
					pub fn n(e: &crate::E) -> i32 {
						if e == crate::E::Second {
							return 1;
						}
						return 0;
					}
				}
				
				struct Other;
				
				impl Other {
					fn m() -> i32 {
						if crate::E::First == crate::E::Second {
							return 1;
						}
						return 0;
					}
				}
				""");
	}
}
