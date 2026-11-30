import org.junit.jupiter.api.Test;

public class InheritanceTest {

	// Output decision: a subclass composes its superclass as a `base` field
	// (`struct B { base: A, … }`); inherited fields are reached through
	// `self.base.` instead of being flattened into the subclass struct. Every class
	// with a class superclass composes one, even a superclass that has no fields of
	// its own — an inherited method and `super.<member>` are called through that half
	// too — and a superclass this run never prints composes the assumed crate that
	// owns it (D-JDK: `base: java::lang::RuntimeException`). The half is added after
	// every crate is preanalyzed, so a subclass may be declared before its superclass.

	@Test
	public void canConvertClassWithExtends() {
		String java = """
			class A { int b; }
			class B extends A { int c = 5; }
			""";
		String expected = """
			struct A {
				b: i32,
			}
			
			struct B {
				base: A,
				c: i32,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertClassWithConstructors() {
		String java = """
			class A { int x = 10; }
			class B extends A { int y = 20; }
			""";
		String expected = """
			struct A {
				x: i32,
			}
			
			struct B {
				base: A,
				y: i32,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertClassWithStaticMethods() {
		String java = """
			class A { static void m(); }
			class B extends A { static void n(); }
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m() {}
			}
			
			struct B {
				base: A,
			}
			
			impl B {
				fn n() {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Analysis order: an `impl <super> for <sub>` block re-prints the superclass
	// signatures, so they must already be analyzed when the subclass is declared first —
	// an unanalyzed signature prints `null` for its parameters and return type. The
	// subclass's composed `base` half comes from the same after-preanalysis pass, so
	// declaring the subclass first no longer leaves a body reading an undeclared field.
	@Test
	public void canConvertSubclassDeclaredBeforeItsSuperclass() {
		String java = """
			class B extends A { void g(); }
			class A { int f(int x) { return x; } }
			""";
		String expected = """
			trait B: A {
				fn g(&self);
			}
			
			struct B {
				base: A,
			}
			
			impl A for B {
				fn f(&self, x: i32) -> i32 { x }
			}
			
			impl B for B {
				fn g(&self) {}
			}
			
			trait A {
				fn f(&self, x: i32) -> i32;
			}
			
			struct A;
			
			impl A for A {
				fn f(&self, x: i32) -> i32 { x }
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Output decision: superclasses get a trait that subclasses implement
	// (via supertraits); each class re-implements its ancestors’ traits.

	@Test
	public void canConvertClassWithDefaultMethods() {
		String java = """
			class A { void f(); }
			class B extends A { void g(); }
			""";
		String expected = """
			trait A {
				fn f(&self);
			}
			
			struct A;
			
			impl A for A {
				fn f(&self) {}
			}
			
			trait B: A {
				fn g(&self);
			}
			
			struct B {
				base: A,
			}
			
			impl A for B {
				fn f(&self) {}
			}
			
			impl B for B {
				fn g(&self) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertInheritance() {
		String java = """
			class A {
				int x;
				int getX() { return x; }
				void setX(int x) { this.x = x; }
			}
			
			class B extends A {
				int y;
				@Override
				int getX() { return 0; }
				int getY() { return y; }
				void setY(int y) { this.y = y; }
			}
			
			class C extends B {
				int z;
				int getZ() { return z; }
				void setZ(int z) { this.z = z; }
			}
			""";
		String expected = """
			trait A {
				fn get_x(&self) -> i32;
				fn set_x(&mut self, x: i32);
			}
			
			struct A {
				x: i32,
			}
			
			impl A for A {
				fn get_x(&self) -> i32 { self.x }
				fn set_x(&mut self, x: i32) { self.x = x }
			}
			
			trait B: A {
				fn get_y(&self) -> i32;
				fn set_y(&mut self, y: i32);
			}
			
			struct B {
				base: A,
				y: i32,
			}
			
			impl A for B {
				fn get_x(&self) -> i32 { 0 }
				fn set_x(&mut self, x: i32) { self.base.x = x }
			}
			
			impl B for B {
				fn get_y(&self) -> i32 { self.y }
				fn set_y(&mut self, y: i32) { self.y = y }
			}
			
			trait C: B {
				fn get_z(&self) -> i32;
				fn set_z(&mut self, z: i32);
			}
			
			struct C {
				base: B,
				z: i32,
			}
			
			impl A for C {
				fn get_x(&self) -> i32 { 0 }
				fn set_x(&mut self, x: i32) { self.base.base.x = x }
			}
			
			impl B for C {
				fn get_y(&self) -> i32 { self.base.y }
				fn set_y(&mut self, y: i32) { self.base.y = y }
			}
			
			impl C for C {
				fn get_z(&self) -> i32 { self.z }
				fn set_z(&mut self, z: i32) { self.z = z }
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Rollback of D7: the subclass struct holds its superclass as `base`; a field of
	// the superclass is read and written through `self.base.`, and that write is what
	// makes `write` take `&mut self`.
	@Test
	public void canConvertInheritedFieldAccessToRust() {
		String java = """
			class A {
				int x;
			}
			
			class B extends A {
				int y;
				int sum() { return x + this.y; }
				void write(int v) { x = v; }
			}
			""";
		String expected = """
			struct A {
				x: i32,
			}
			
			trait B {
				fn sum(&self) -> i32;
				fn write(&mut self, v: i32);
			}
			
			struct B {
				base: A,
				y: i32,
			}
			
			impl B for B {
				fn sum(&self) -> i32 { self.base.x + self.y }
				fn write(&mut self, v: i32) { self.base.x = v }
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D5: empty traits get braces (`trait B;` is a Rust parse error);
	// D6: `impl` for same-crate traits uses the bare name (`impl B for A`, not `crate::B`)
	@Test
	public void canConvertInterfaceWithImplements() {
		String java = """
			interface B {};
			class A implements B { }
			""";
		String expected = """
			trait B {}
			
			struct A;
			
			impl B for A {}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D5: empty traits get braces (`trait X;` is a Rust parse error);
	// D6: `impl` for same-crate traits uses the bare name (`impl B for A`, not `crate::B`)
	@Test
	public void canConvertClassWithMultipleImplementations() {
		String java = """
			interface B {};
			interface C {};
			class A implements B, C { }
			""";
		String expected = """
			trait B {}
			
			trait C {}
			
			struct A;
			
			impl B for A {}
			
			impl C for A {}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D22: trait method bodies indented at body level (T11 re-indented RustInterface output)
	@Test
	public void canConvertDefaultInterfaceMethodToRust() {
		Java2Rust.assertConversion(
			"""
				public interface I {
					void a();
					default void b() { System.out.println("b"); }
				}
				public class C implements I {
					public void a() {}
				}
				""", """
				pub trait I {
					fn a(&self);
				
					fn b(&self) {
						System::out.println("b");
					}
				}
				
				pub struct C;
				
				impl C {
					pub fn a(&self) {}
				}
				
				impl crate::I for C {}""");
	}

	// D22: trait method bodies indented at body level (T11 re-indented RustInterface output)
	@Test
	public void canConvertPrivateInterfaceMethodToRust() {
		Java2Rust.assertConversion(
			"""
				public interface I {
					default void a() { helper(); }
					private void helper() {}
				}
				""", """
				pub trait I {
					fn a(&self) {
						self.helper();
					}
				
					fn helper(&self) {}
				}""");
	}

	// A constructor-delegation statement calls the constructed class's `new`: `this(…)`
	// names the item's own struct, `super(…)` the declared superclass the subclass also
	// composes as `base: A`. `super()` of a class with no `extends` clause builds
	// `java.lang.Object`, which the model never represents, so it prints nothing.
	@Test
	public void canConvertConstructorDelegationToRust() {
		String java = """
			class A { int x; A() { this(5); } A(int x) { super(); this.x = x; } }
			class B extends A { B() { super(3); } }
			""";
		String expected = """
			struct A {
				x: i32,
			}
			
			impl A {
				fn new() -> crate::A {
					let mut self_ = A::new(5);
					self_
				}
			
				fn new(x: i32) -> crate::A {
					let mut self_ = A {
						x: 0,
					};
			
					self_.x = x;
					self_
				}
			}
			
			struct B {
				base: A,
			}
			
			impl B {
				fn new() -> crate::B {
					let mut self_ = B {
						base: A::new(3),
					};
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Declaration order: both the composed half and the inherited-member lookup run
	// after every crate is preanalyzed, so a subclass declared before its superclass
	// reads its inherited field instead of one its struct never declared.
	@Test
	public void canReachAnInheritedMemberOfASuperclassDeclaredLater() {
		String java = """
			class B extends A { int m2() { return m() + x; } }
			class A { int x = 1; int m() { return 1; } }
			""";
		String expected = """
			trait B: A {
				fn m2(&self) -> i32;
			}
			
			struct B {
				base: A,
			}
			
			impl A for B {
				fn m(&self) -> i32 { 1 }
			}
			
			impl B for B {
				fn m2(&self) -> i32 { self.m() + self.base.x }
			}
			
			trait A {
				fn m(&self) -> i32;
			}
			
			struct A {
				x: i32,
			}
			
			impl A for A {
				fn m(&self) -> i32 { 1 }
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canComposeABaseFieldForASuperclassWithoutFields() {
		String java = """
			class B { int m() { return 1; } }
			class A extends B { void n() { super.m(); } }
			""";
		String expected = """
			trait B {
				fn m(&self) -> i32;
			}
			
			struct B;
			
			impl B for B {
				fn m(&self) -> i32 { 1 }
			}
			
			trait A: B {
				fn n(&self);
			}
			
			struct A {
				base: B,
			}
			
			impl B for A {
				fn m(&self) -> i32 { 1 }
			}
			
			impl A for A {
				fn n(&self) { self.base.m() }
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D-JDK: the JDK is never transpiled, a `java` crate mirroring it is assumed, so
	// a JDK superclass composes that crate’s own type — the same crate a `super(…)`
	// delegation already calls (`RuntimeException::new(…)`).
	@Test
	public void canComposeABaseFieldFromTheAssumedJdkCrate() {
		String java = """
			class E extends RuntimeException { void n() { super.printStackTrace(); } }
			""";
		String expected = """
			struct E {
				base: java::lang::RuntimeException,
			}
			
			impl E {
				fn n(&self) {
					self.base.printStackTrace();
				}
			}
			
			impl java::io::Serializable for E {}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A supertrait the solver cannot resolve prints from the text of the `extends` clause
	// it was written in, marked like every other unknown type.
	@Test
	public void canPrintAnUnresolvableSupertraitFromItsSourceText() {
		String java = """
			interface A extends Foo { }
			""";
		String expected = """
			trait A: /* Java */ Foo {}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A static inherited through the chain is still declared in the class that declares it, so
	// the subclass body reaches it at that declaration site (D-CONST) rather than through `base.`,
	// and calling the superclass's static method — which writes that static — does not make the
	// instance method take `&mut self`.
	@Test
	public void canReachAnInheritedStaticByItsDeclarationSite() {
		String java = """
			class P {
				static int count;
				static void bump() { count++; }
			}
			class Q extends P {
				void n() { bump(); count = 2; }
			}
			""";
		String expected = """
			struct P;
			
			impl P {
				fn bump() {
					crate::count += 1;
				}
			}
			
			static count: i32;
			
			trait Q {
				fn n(&self);
			}
			
			struct Q {
				base: P,
			}
			
			impl Q for Q {
				fn n(&self) {
					crate::P::bump();
					crate::count = 2;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

}
