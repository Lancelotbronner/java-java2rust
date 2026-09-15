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
				fn day_name(&self, day: i32) -> String {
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
}
