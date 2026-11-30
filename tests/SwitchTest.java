import org.junit.jupiter.api.Test;

public class SwitchTest {

	@Test
	public void canConvertSwitchToMatch() {
		String java = """
			class A {
				String dayName(int day) {
					switch (day) {
						case 1: return "Monday";
						case 2: return "Tuesday";
						default: return "Unknown";
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn day_name(&self, day: i32) -> java::lang::String {
					match day {
						1 => "Monday",
						2 => "Tuesday",
						_ => "Unknown",
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertSwitchExpressionToMatch() {
		String java = """
			class A {
				int square(int x) {
					return switch (x) {
						case 0 -> 0;
						case 1 -> 1;
						default -> x * x;
					};
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn square(&self, x: i32) -> i32 {
					match x {
						0 => 0,
						1 => 1,
						_ => x * x,
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertSwitchWithBlocks() {
		String java = """
			class A {
				void process(int code) {
					switch (code) {
						case 1:
							System.out.println("one");
							System.out.println(1);
							break;
						case 2:
							System.out.println("two");
							System.out.println(2);
							break;
						default:
							System.out.println("other");
							System.out.println(code);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn process(&self, code: i32) {
					match code {
						1 => {
							System::out.println("one");
							System::out.println(1);
						},
						2 => {
							System::out.println("two");
							System::out.println(2);
						},
						_ => {
							System::out.println("other");
							System::out.println(code);
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertSwitchOnStringToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int switchString(String s) {
						switch (s) {
							case "a": return 1;
							default: return 0;
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn switch_string(&self, s: &java::lang::String) -> i32 {
						match s {
							"a" => 1,
							_ => 0,
						}
					}
				}""");
	}

	@Test
	public void canConvertYieldToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int m(String s) {
						return switch (s) {
							case "a" -> {
								yield 1;
								return 0;
							}
							default -> 0;
						};
					}
				}
				""", """
				pub struct A;
				
				impl A {
					gen fn m(&self, s: &java::lang::String) -> i32 {
						return match s {
							"a" => yield 1,
							_ => 0,
						};
					}
				}""");
	}

	// D8/D21: a switch expression in tail position is a bare `match`, no `return`; arms indented
	@Test
	public void canConvertSwitchExpressionWithDefaultToRust() {
		String java = """
			public class A {
				int m(int x) { return switch (x) { case 1 -> 10; case 2 -> 20; default -> 0; }; }
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self, x: i32) -> i32 {
					match x {
						1 => 10,
						2 => 20,
						_ => 0,
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D8/D21: a switch expression in tail position is a bare `match`, no `return`; arms indented
	@Test
	public void canConvertSwitchExpressionNoDefaultToRust() {
		String java = """
			public class A {
				int m(boolean x) { return switch (x) { case true -> 1; }; }
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self, x: bool) -> i32 {
					match x {
						true => 1,
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
