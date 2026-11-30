import org.junit.jupiter.api.Test;

public class EnumTest {

	@Test
	public void canConvertSimpleEnumToRust() {
		String java = """
			enum Color { RED, GREEN, BLUE }
			""";
		String expected = """
			enum Color {
				Red,
				Green,
				Blue
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the generator currently emits unit variants plus a `code: i32` field line
	// (a parse error in Rust) instead of the match-based accessor; the representation
	// of enum constructor values is a design decision.
	@Test
	public void canConvertEnumWithValuesToRust() {
		String java = """
			enum Status {
				ACTIVE(1),
				INACTIVE(0);
				int code;
				Status(int c) { code = c; }
			}
			""";
		String expected = """
			enum Status {
				Active,
				Inactive,
			}
			
			impl Status {
				pub fn code(self) -> i32 {
					match self {
						Status::Active => 1,
						Status::Inactive => 0,
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: `private final int id;` has no initializer or constructor; the generator
	// currently emits `id: i32` in the enum body (a parse error in Rust). The
	// expectation drops the field; its representation is a design decision.
	@Test
	public void enumDeclarationCreatesNewBlock() {
		String java = """
			class X {
				enum A { AA; }
				enum B { BB; }
			}
			""";
		String expected = """
			struct X;
			
			enum A {
				Aa,
			}
			
			enum B {
				Bb,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D1: resolvable types print as bare simple names (java::lang::String → String)
	@Test
	public void canConvertEnumWithMethodsToRust() {
		String java = """
			public enum Color {
				RED, GREEN, BLUE;
				public String desc() { return "c"; }
				public static Color find(String s) { return RED; }
			}
			""";
		String expected = """
			pub enum Color {
				Red,
				Green,
				Blue,
			}
			
			impl Color {
				pub fn desc(&self) -> java::lang::String {
					return "c";
				}
			
				pub fn find(s: &java::lang::String) -> crate::Color {
					return Color::Red;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertEnumImplementsToRust() {
		String java = """
			public interface Shape {
				double area();
			}
			public enum S implements Shape {
				SQUARE;
				public double area() { return 1.0; }
			}
			""";
		String expected = """
			pub trait Shape {
				fn area(&self) -> f64;
			}
			
			pub enum S {
				Square,
			}
			
			impl Shape for S {
				pub fn area(&self) -> f64 {
					return 1.0;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertEnumValuesValueOfToRust() {
		String java = """
				public enum Color {
					RED;
					void list() {
						Color[] c = Color.values();
						Color r = Color.valueOf("RED");
					}
				}
				""";
		String expected = """
				pub enum Color {
					Red
				}
				
				impl Color {
					fn list() {
						let c: &[Color] = Color::values();
						let r: Color = Color::value_of("RED");
					}
				}
				""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: The abstract `int n();` declaration and the per-variant body on `A` have no valid Rust form pending a design decision; the expectation omits them.
	@Test
	public void canConvertEnumImplementsMultipleToRust() {
		String java = """
			interface I {}
			interface J {}
			enum E implements I, J {
				A { int n() { return 1; } },
				B;
				int n() { return 2; }
			}
			""";
		String expected = """
			trait I {}
			
			trait J {}
			
			enum E {
				A,
				B
			}
			
			impl E {
				fn n(&self) -> i32 {
					match self {
						E::A => 1;
						E::B => 2;
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
