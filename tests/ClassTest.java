import org.junit.jupiter.api.Test;

public class ClassTest {

	@Test
	public void canConvertFieldDeclaration() {
		String java = """
			class A { int i; }
			""";
		String expected = """
			struct A {
				i: i32,
			}
			""";
		Java2Rust.assertConversion(java, expected);

		// A field initializer becomes a struct-field default, even when there is no constructor.
		String java2 = """
			class A { int i = 1; }
			""";
		String expected2 = """
			struct A {
				i: i32 = 1,
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	@Test
	public void canConvertNonConstantFieldInitializer() {
		String java = """
			class A { int i = next(); static int next() { return 1; } }
			""";
		String expected = """
			struct A {
				i: i32 = crate::A::next(),
			}

			impl A {
				fn next() -> i32 {
					return 1;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertMethodParameter() {
		String java = """
			class A { void m(int i) { } }
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self, i: i32) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Final field initializers are retained as struct-field defaults.
	@Test
	public void canConvertClassWithFinalVariables() {
		String java = """
			class A { final int a = 10; }
			""";
		String expected = """
			struct A {
				a: i32 = 10,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertVariableDeclaration() {
		String java = """
			class A { void m() { int i; } }
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self) {
					let i: i32;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		String java2 = """
			class A { void m() { int i = 2; } }
			""";
		String expected2 = """
			struct A;
			
			impl A {
				fn m(&self) {
					let i: i32 = 2;
				}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	// Instance methods take `&self`; static methods have no receiver.
	@Test
	public void putSelfAsParam() {
		String java = """
			class A { void method() { } }
			""";
		String expected = """
			struct A;
			
			impl A {
				fn method(&self) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		String java2 = """
			class A { static void staticMethod() { } }
			""";
		String expected2 = """
			struct A;
			
			impl A {
				fn static_method() {}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	@Test
	public void staticsBecomeConstsOrModuleGlobals() {
		// A `static final` with a compile-time constant initializer becomes a `const`;
		// `static` is not legal inside `impl`.
		String java = """
			class A { static final int MASK = 0x7; static final int BITS = 8; int n; }
			""";
		String expected = """
			struct A {
				n: i32,
			}
			
			impl A {
				const MASK: i32 = 0x7;
			
				const BITS: i32 = 8;
			}
			""";
		Java2Rust.assertConversion(java, expected);

		// D-JDK: a JDK primitive static (`Integer.MAX_VALUE`) is a constant in the
		// assumed `java` crate, so an initializer built from it stays a `const`.
		String java2 = """
			class A { public static final int MAX = Integer.MAX_VALUE >> 3; }
			""";
		String expected2 = """
			struct A;
			
			impl A {
				pub const MAX: i32 = Integer::MAX_VALUE /* signed */ >> 3;
			}
			""";
		Java2Rust.assertConversion(java2, expected2);

		// Not final: a global, and globals live outside `impl`.
		String java3 = """
			class A { static int counter = 0; int n; }
			""";
		String expected3 = """
			struct A {
				n: i32,
			}
			
			static counter: i32 = 0;
			""";
		Java2Rust.assertConversion(java3, expected3);

		// Final but computed at runtime (`System.lineSeparator()`): stays a global.
		String java4 = """
			class A { public static final String NAME = System.lineSeparator(); }
			""";
		String expected4 = """
			struct A;
			
			pub static NAME: java::lang::String = System::lineSeparator();
			""";
		Java2Rust.assertConversion(java4, expected4);

		// Both kinds in one class: the consts in the impl, the global after it.
		String java5 = """
			class A { public static final int MAX = 4; public static int counter = 0; }
			""";
		String expected5 = """
			struct A;
			
			impl A {
				pub const MAX: i32 = 4;
			}
			
			pub static counter: i32 = 0;
			""";
		Java2Rust.assertConversion(java5, expected5);

		// A constant initializer may refer to another constant static: an `impl` block does
		// not bring its own consts into scope, so the initializer of a sibling const reaches
		// it through the item path.
		String java6 = """
			class A { static final int BITS = 8; static final int MASK = BITS - 1; int n; }
			""";
		String expected6 = """
			struct A {
				n: i32,
			}
			
			impl A {
				const BITS: i32 = 8;
			
				const MASK: i32 = crate::A::BITS - 1;
			}
			""";
		Java2Rust.assertConversion(java6, expected6);

		// … including across classes, where the reference carries the crate path.
		String java7 = """
			class A { public static final int BITS = 8; } class B { public static final int MASK = A.BITS - 1; }
			""";
		String expected7 = """
			struct A;
			
			impl A {
				pub const BITS: i32 = 8;
			}
			
			struct B;
			
			impl B {
				pub const MASK: i32 = crate::A::BITS - 1;
			}
			""";
		Java2Rust.assertConversion(java7, expected7);
	}

	@Test
	public void mutSelfPropagatesThroughCallsOnThis() {
		// A call made on `this` (written or implied) forwards the callee's `&mut self` to the
		// caller; the callee's position in the class must not matter (see D-MUT).
		String java = """
			class A { void m() { k(); } void k() { n = 1; } int n; }
			""";
		String expected = """
			struct A {
				n: i32,
			}
			
			impl A {
				fn m(&mut self) {
					self.k();
				}
			
				fn k(&mut self) {
					self.n = 1;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		// An explicit `this` receiver counts the same as an implied one.
		String java2 = """
			class A { int n; void m() { this.k(); } void k() { n = 1; } }
			""";
		String expected2 = """
			struct A {
				n: i32,
			}
			
			impl A {
				fn m(&mut self) {
					self.k();
				}
			
				fn k(&mut self) {
					self.n = 1;
				}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);

		// Indirect mutation: the whole chain has to take `&mut self`.
		String java3 = """
			class A { int n; void m() { j(); } void j() { k(); } void k() { n = 1; } }
			""";
		String expected3 = """
			struct A {
				n: i32,
			}
			
			impl A {
				fn m(&mut self) {
					self.j();
				}
			
				fn j(&mut self) {
					self.k();
				}
			
				fn k(&mut self) {
					self.n = 1;
				}
			}
			""";
		Java2Rust.assertConversion(java3, expected3);

		// A call that mutates nothing keeps `&self`.
		String java4 = """
			class A { int n; void m() { k(); } int k() { return n; } }
			""";
		String expected4 = """
			struct A {
				n: i32,
			}
			
			impl A {
				fn m(&self) {
					self.k();
				}
			
				fn k(&self) -> i32 {
					return self.n;
				}
			}
			""";
		Java2Rust.assertConversion(java4, expected4);

		// A field of the class is owned by `self`, so mutating through it mutates `self`.
		String java5 = """
			class B { int n; void k() { n = 1; } } class A { B b; void m() { b.k(); } }
			""";
		String expected5 = """
			struct B {
				n: i32,
			}
			
			impl B {
				fn k(&mut self) {
					self.n = 1;
				}
			}
			
			struct A {
				b: crate::B,
			}
			
			impl A {
				fn m(&mut self) {
					self.b.k();
				}
			}
			""";
		Java2Rust.assertConversion(java5, expected5);

		// A parameter receiver is not `self`.
		String java6 = """
			class B { int n; void k() { n = 1; } } class A { void m(B b) { b.k(); } }
			""";
		String expected6 = """
			struct B {
				n: i32,
			}
			
			impl B {
				fn k(&mut self) {
					self.n = 1;
				}
			}
			
			struct A;
			
			impl A {
				fn m(&self, b: &crate::B) {
					b.k();
				}
			}
			""";
		Java2Rust.assertConversion(java6, expected6);

		// A closure that writes the enclosing instance's field mutates `self`.
		String java7 = """
			class A { int n; void m() { Runnable x = () -> { n = 1; }; } }
			""";
		String expected7 = """
			struct A {
				n: i32,
			}
			
			impl A {
				fn m(&mut self) {
					let x: Runnable = || {
						self.n = 1;
					};
				}
			}
			""";
		Java2Rust.assertConversion(java7, expected7);
	}

	// A static initializer block has no Rust equivalent: its body is translated, so the model's own
	// call shapes show, and then commented out, with the block reported on stderr.
	@Test
	public void canCommentOutAStaticInitializerBlock() {
		String java = """
			class A {
				static int[] F;
				static { F = new int[]{1, 2}; m(); }
				static void m() { }
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				// init {  // Rust has no static initializer
				// 	crate::F = &[1, 2];
				// 	crate::A::m();
				// }
			
				fn m() {}
			}
			
			static F: &[i32];
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// An instance initializer block is the same construct in the other form: commented out, its
	// writes belonging to the constructor the model builds.
	@Test
	public void canCommentOutAnInstanceInitializerBlock() {
		String java = """
			class A {
				int[] f;
				{ f = new int[]{1, 2}; }
			}
			""";
		String expected = """
			struct A {
				f: &[i32],
			}
			
			impl A {
				// init {  // Rust has no instance initializer, so its writes belong in the constructor
				// 	self.f = &[1, 2];
				// }
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A type the solver cannot resolve keeps the `/* Java */` marker every other unknown
	// type prints: why the lookup failed is a stderr report on the type's node, not text
	// pasted into a Rust signature.
	@Test
	public void canPrintAnUnresolvableTypeInASignature() {
		String java = """
			class A {
				Foo f;
				Foo m() { return null; }
			}
			""";
		String expected = """
			struct A {
				f: /* Java */ Foo,
			}
			
			impl A {
				fn m(&self) -> /* Java */ Foo {
					unimplemented!();
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A static member is not part of the struct: D-CONST prints a compile-time constant as a `const`
	// inside the item's `impl` block and any other static as a module-level `static` beside the item,
	// so a body reaches it through that path — carrying the type segment only for a `const`, which
	// lives inside the impl block. A static method has no `self` at all, so `self.` there resolves
	// nowhere; the reference also keeps the spelling the static is declared under, which is why a
	// camelCase static stays camelCase instead of dangling as a snake_case name.
	@Test
	public void canReachAStaticFieldByItsOwnPathFromAStaticMethod() {
		String java = """
			class A {
				static int maxLength;
				static int myLength = 3;
				static final int CAP = 4;
				static void m() { maxLength = myLength + CAP; }
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				const CAP: i32 = 4;
			
				fn m() {
					crate::maxLength = crate::myLength + crate::A::CAP;
				}
			}
			
			static maxLength: i32;
			
			static myLength: i32 = 3;
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The same member read next to a real instance field: only the field composes into the struct,
	// and only a write to one makes the method take `&mut self`.
	@Test
	public void canReachStaticsNextToAnInstanceFieldByTheirOwnPath() {
		String java = """
			class A {
				int n;
				static int count = 1;
				static final int CAP = 9;
				void m() { n = count + CAP; }
				void r() { if (n == count) {} }
			}
			""";
		String expected = """
			struct A {
				n: i32,
			}
			
			impl A {
				const CAP: i32 = 9;
			
				fn m(&mut self) {
					self.n = crate::count + crate::A::CAP;
				}
			
				fn r(&self) {
					if self.n == crate::count {}
				}
			}
			
			static count: i32 = 1;
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Calling a static method is a call on the type, not on the instance: it neither prints through
	// `self` nor makes the caller take `&mut self`, however much that static method writes.
	@Test
	public void canKeepAStaticMethodCallFromMutatingTheCaller() {
		String java = """
			class A {
				int n;
				static int total;
				static void reset() { total = 0; }
				void m() { reset(); }
			}
			""";
		String expected = """
			struct A {
				n: i32,
			}
			
			impl A {
				fn reset() {
					crate::total = 0;
				}
			
				fn m(&self) {
					crate::A::reset();
				}
			}
			
			static total: i32;
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Across classes, the static of another class is still reached where D-CONST put it: the module
	// for a global, the item for a constant.
	@Test
	public void canReachAStaticsOfAnotherClassByItsDeclarationSite() {
		String java = """
			class A {
				static final int C = 7;
				static int v;
			}
			class B {
				static void m() { A.v = A.C; }
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				const C: i32 = 7;
			}
			
			static v: i32;
			
			struct B;
			
			impl B {
				fn m() {
					crate::v = crate::A::C;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

}
