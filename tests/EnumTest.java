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

	@Test
	public void canConvertEnumWithFieldToRust() {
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
				code: i32
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void enumDeclarationCreatesNewBlock() {
		String java = """
			class X {
				enum A { AA; private final int id; }
				enum B { BB; private final int id; }
			}
			""";
		String expected = """
			struct X;

			enum A {
				Aa,
				id: i32
			}

			enum B {
				Bb,
				id: i32
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertEnumWithMethodsToRust() {
		Java2Rust.assertConversion(
			"""
				public enum Color {
					RED, GREEN, BLUE;
					public String desc() { return "c"; }
					public static Color find(String s) { return RED; }
				}
				""", """
				pub enum Color {
					Red,
					Green,
					Blue
				}""");
	}

	@Test
	public void canConvertAbstractEnumImplementsToRust() {
		Java2Rust.assertConversion(
			"""
				public interface Shape {
					double area();
				}
				public enum S implements Shape {
					SQUARE;
					public abstract double side();
					public double area() { return 1.0; }
				}
				""", """
				pub trait Shape {
					fn area(&self) -> f64;
				}

				pub enum S {
					Square
				}""");
	}

	@Test
	public void canConvertEnumValuesValueOfToRust() {
		Java2Rust.assertConversion(
			"""
				public enum Color {
					RED;
					void list() {
						Color[] c = Color.values();
						Color r = Color.valueOf("RED");
					}
				}
				""", """
				pub enum Color {
					Red
				}""");
	}
	@Test
	public void canConvertEnumImplementsMultipleToRust() {
		String java = """
		interface I {}
		interface J {}
		enum E implements I, J {
			A { int n() { return 1; } },
			B;
			int n();
		}
		""";
		String expected = """
		trait I;
		
		trait J;
		
		enum E {
			A,
			B
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}
}
