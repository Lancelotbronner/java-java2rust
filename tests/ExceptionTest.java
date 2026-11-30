import org.junit.jupiter.api.Test;

public class ExceptionTest {

	@Test
	public void canConvertTryCatchToRust() {
		String java = """
			class A {
				void risky() {
					try {
						System.out.println("trying");
					} catch (Exception e) {
						System.out.println("error");
					}
				}
			}
			""";
		// TODO: the generator emits a bare `Ok` arm (E0530, shadows the tuple variant)
		// and `Err(e)?` in a unit fn (E0277); the expectation uses `Ok(_) => ()` and
		// drops the rethrow. `System` has no Rust mapping pending a design decision.
		String expected = """
			struct A;
			
			impl A {
				fn risky(&self) {
					let r0 = 'try0: {
						System::out.println("trying");
						break 'try0 Ok(());
					};
					match r0 {
						Err(e) if java::lang::instance_of::<Exception>(e) => {
							System::out.println("error");
						},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The Rust `match` arm is what binds the exception, so the arm must use the
	// Java catch parameter's own name: it used to hardcode `e`, leaving every body
	// that names its parameter differently referring to a variable the generated code
	// never declares.
	@Test
	public void canConvertCatchParameterNameToRust() {
		String java = """
			class A {
				void risky() {
					try {
						System.out.println("trying");
					} catch (Exception ex) {
						System.out.println(ex);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn risky(&self) {
					let r0 = 'try0: {
						System::out.println("trying");
						break 'try0 Ok(());
					};
					match r0 {
						Err(ex) if java::lang::instance_of::<Exception>(ex) => {
							System::out.println(ex);
						},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: `IllegalStateException` is not resolved (E0433); the expected Java-name
	// mapping is a design decision. The form is otherwise valid.
	@Test
	public void canConvertThrowToRust() {
		String java = """
			class A {
				void risky() {
					throw new IllegalStateException("bad");
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn risky(&self) /* thrown(java.lang.IllegalStateException) */ {
					return Err(IllegalStateException::new("bad"));
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the generator concatenates the multi-catch types into one name with a
	// trailing `|` (a parse error in Rust); the expectation uses an or-pattern.
	// The rethrow arm (`Err(e)?`) is invalid in a unit fn; the expectation drops it.
	// `System` and `Exception` have no Rust mapping pending a design decision.
	@Test
	public void canConvertMultiCatchWithFinallyToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() {
						try {
							throw new IllegalStateException();
						} catch (IllegalArgumentException | IllegalStateException e) {
							System.out.println(e);
						} catch (Exception e) {
							System.out.println(e);
						} finally {
							System.out.println("end");
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.lang.IllegalStateException) */ {
						let r0 = 'try0: {
							break 'try0 Err(IllegalStateException::new());
							break 'try0 Ok(());
						};
						match r0 {
							Err(e) if java::lang::instance_of::<IllegalArgumentException>(e) || java::lang::instance_of::<IllegalStateException>(e) => {
								System::out.println(e);
							},
							Err(e) if java::lang::instance_of::<Exception>(e) => {
								System::out.println(e);
							},
							Err(_) => (),
							Ok(_) => (),
						}
						System::out.println("end");
				
					}
				}""");
	}

	// TODO: the generator emits a bare `Ok` arm (E0530) and `Err(e)?` rethrows in a
	// unit fn (E0277); the expectation drops the rethrows. `IllegalStateException`
	// and `System` have no Rust mapping pending a design decision.
	@Test
	public void canConvertNestedTryRethrowToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() throws IllegalStateException {
						try {
							try {
								throw new IllegalStateException();
							} catch (IllegalStateException e) {
								throw e;
							}
						} catch (IllegalStateException e) {
							System.out.println(e);
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.lang.IllegalStateException) */ {
						let r0 = 'try0: {
							let r1 = 'try1: {
								break 'try1 Err(IllegalStateException::new());
								break 'try1 Ok(());
							};
							match r1 {
								Err(e) if java::lang::instance_of::<IllegalStateException>(e) => {
									break 'try0 Err(e);
								},
								Err(_) => (),
								Ok(_) => (),
							}
							break 'try0 Ok(());
						};
						match r0 {
							Err(e) if java::lang::instance_of::<IllegalStateException>(e) => {
								System::out.println(e);
							},
							Err(_) => (),
							Ok(_) => (),
						}
					}
				}""");
	}

	// TODO: the generator wraps the resource in a parenthesized `let` expression (a
	// parse error); the expectation uses a block so the resource drops at its end.
	// The fully-qualified `java.io.StringWriter` is a parse error in Rust; the
	// expectation uses the bare name, whose mapping is a design decision (E0433).
	// The rethrow arm is invalid in a unit fn; the expectation drops it.
	@Test
	public void canConvertTryWithResourcesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() throws Exception {
						try (java.io.StringWriter c = new java.io.StringWriter()) {
							System.out.println("x");
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.lang.Exception) */ {
						let r0 = 'try0: {
							{ let c: StringWriter = StringWriter::new(); System::out.println("x"); }
							break 'try0 Ok(());
						};
						match r0 {
							Err(_) => (),
							Ok(_) => (),
						}
					}
				}""");
	}

	// TODO: the fully-qualified `java.io.IOException::new(...)` is a parse error in
	// Rust (a dotted path cannot be followed by `::`); the expectation uses the bare
	// name, which is unresolved (E0433) pending a Java-name mapping decision.
	@Test
	public void canConvertCheckedUncheckedExceptionsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() throws java.io.IOException {
						throw new java.io.IOException("io");
					}
					void n() {
						throw new IllegalStateException("ise");
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.io.IOException) */ {
						return Err(IOException::new("io"));
					}
				
					fn n(&self) /* thrown(java.lang.IllegalStateException) */ {
						return Err(IllegalStateException::new("ise"));
					}
				}""");
	}

	// TODO: the generator concatenates the multi-catch types with a trailing `|`
	// (a parse error); the expectation uses an or-pattern. `Err(e)?` is invalid in
	// an `i32` fn (E0277) and the `Ok` arm's `()` value is not the fn's return type:
	// the try→match control-flow representation is a design gap; the expectation's
	// arms all diverge with the Java returns.
	@Test
	public void canConvertMultiCatchOrSyntaxToRust() {
		String java = """
			public class A {
				int m() { try { return 1; } catch (RuntimeException | Error e) { return 2; } }
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self) -> i32 {
					let r0 = 'try0: {
						return 1;
						break 'try0 Ok(());
					};
					match r0 {
						Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<Error>(e) => {
							return 2;
						},
						Err(_) => {
							return 2;
						},
						Ok(_) => {
							return 1;
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the generator wraps the two resource `let`s in a parenthesized
	// expression (a parse error); the expectation uses a block so the resources
	// drop at its end. `in` is a Rust keyword; the generator escapes it as the
	// raw identifier `r#in`. The FQNs are
	// parse errors; the bare names are unresolved (E0433). The rethrow arm is
	// invalid in an `i32` fn; the expectation drops it.
	@Test
	public void canConvertMultipleResourcesToRust() {
		String java = """
			public class A {
				int m() throws java.io.IOException {
					try (java.io.Reader in = new java.io.StringReader("a");
					java.io.Writer out = new java.io.StringWriter()) {
						out.write(in.toString());
					}
					return 1;
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self) -> i32 {
					let r0 = 'try0: {
						{ let r#in: Reader = StringReader::new("a");
						let out: Writer = StringWriter::new(); out.write(&r#in.toString()); }
						break 'try0 Ok(());
					};
					match r0 {
						Err(_) => (),
						Ok(_) => (),
					}
					return 1;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the input was invalid Java (an `int` fn with no return); it now
	// declares `void`. The generator cannot infer the type of the `var` resource
	// (it emits `/* VarTypevar */` where a type is required — a parse error); the
	// expectation uses the expression's type with the FQN prefix dropped. The
	// parenthesized resource `let` is a parse error; the expectation uses a block.
	// The rethrow arm is invalid in a unit fn; the expectation drops it.
	@Test
	public void canConvertAutoCloseableLocalToRust() {
		String java = """
			public class A {
				void n() throws Exception {
					try (var r = new java.io.StringReader("b")) {
						r.read();
					}
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn n(&self) /* thrown(java.lang.Exception) */ {
					let r0 = 'try0: {
						{ let r: StringReader = StringReader::new("b"); r.read(); }
						break 'try0 Ok(());
					};
					match r0 {
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The corpus's most common arm: a `catch (Throwable t)` that logs and rethrows, with a
	// `finally`. The arm binds the Java catch parameter's own name and guards itself with
	// `if java::lang::instance_of::<Throwable>(t)`, the assumed java crate's type test, so a payload
	// of another type falls through to the catch-all arm the way Java would try the next `catch`.
	// The rethrow prints as `break 'try0 Err(t)`, whose label is the try block the
	// enclosing `match` has already left: the error-propagation model is still partial, so this
	// pin records the emitted form.
	@Test
	public void canConvertCatchArmRethrowWithFinallyToRust() {
		String java = """
			public class A {
				void m() {
					try {
						run();
					} catch (Throwable t) {
						log(t);
						throw t;
					} finally {
						clean();
					}
				}
			
				void run() {}
			
				void log(Throwable t) {}
			
				void clean() {}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self) /* thrown(java.lang.Throwable) */ {
					let r0 = 'try0: {
						self.run();
						break 'try0 Ok(());
					};
					match r0 {
						Err(t) if java::lang::instance_of::<Throwable>(t) => {
							self.log(t);
							break 'try0 Err(t);
						},
						Err(_) => (),
						Ok(_) => (),
					}
					self.clean();
			
				}
			
				fn run(&self) {}
			
				fn log(&self, t: &java::lang::Throwable) {}
			
				fn clean(&self) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D-DET: an overloaded call the solver cannot break apart - a `null` argument fits both
	// `pick(String)` and `pick(Object)` - takes its error propagation from what this run
	// registered under that name and arity, not from whichever candidate javaparser's
	// identity-hash-ordered walk reached first. Both candidates throw, so the call propagates
	// and the site prints the same way in every launch.
	@Test
	public void canConvertAmbiguousCallToRustWhenEveryOverloadThrows() {
		String java = """
			public class A {
				void pick(String s) throws Exception { }
				void pick(Object o) throws Exception { }
				void n() {
					try {
						pick(null);
					} catch (Exception e) { }
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn pick(&self, s: &java::lang::String) /* thrown(java.lang.Exception) */ {}
			
				fn pick(&self, o: &java::lang::Object) /* thrown(java.lang.Exception) */ {}
			
				fn n(&self) /* thrown(java.lang.Exception) */ {
					let r0 = 'try0: {
						if let Err(e) = self.pick(null) {
							return Err(e);
						};
						break 'try0 Ok(());
					};
					match r0 {
						Err(e) if java::lang::instance_of::<Exception>(e) => {},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The other half of the same decision: a call is a sure `?` only when every method it
	// could mean propagates. Here `pick(Object)` propagates nothing, so the ambiguous call
	// prints bare rather than borrowing the one throwing overload javaparser happens to try
	// first (which is what used to move the `?` between launches).
	@Test
	public void canConvertAmbiguousCallToRustWhenAnOverloadDoesNotThrow() {
		String java = """
			public class A {
				void pick(String s) throws Exception { }
				void pick(Object o) { }
				void n() {
					try {
						pick(null);
					} catch (Exception e) { }
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn pick(&self, s: &java::lang::String) /* thrown(java.lang.Exception) */ {}
			
				fn pick(&self, o: &java::lang::Object) {}
			
				fn n(&self) /* thrown(java.lang.Exception) */ {
					let r0 = 'try0: {
						self.pick(null);
						break 'try0 Ok(());
					};
					match r0 {
						Err(e) if java::lang::instance_of::<Exception>(e) => {},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The receiver side of that decision: a call written on a field of a type this run declared
	// is decided the same way, through the item the scope's resolved type was registered as
	// (`RustItem.candidates`), so a JDK or dependency scope - which has no item - keeps
	// javaparser's answer instead of guessing.
	@Test
	public void canConvertAmbiguousCallOnAFieldToRust() {
		String java = """
			public class A {
				A other = null;
				void pick(String s) throws Exception { }
				void pick(Object o) throws Exception { }
				void n() {
					try {
						other.pick(null);
					} catch (Exception e) { }
				}
			}
			""";
		String expected = """
			pub struct A {
				other: crate::A,
			}
			
			impl A {
				fn pick(&self, s: &java::lang::String) /* thrown(java.lang.Exception) */ {}
			
				fn pick(&self, o: &java::lang::Object) /* thrown(java.lang.Exception) */ {}
			
				fn n(&self) /* thrown(java.lang.Exception) */ {
					let r0 = 'try0: {
						if let Err(e) = self.other.pick(null) {
							return Err(e);
						};
						break 'try0 Ok(());
					};
					match r0 {
						Err(e) if java::lang::instance_of::<Exception>(e) => {},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The other half of the drift: `FunctionInfo.thrown` hashes by identity, so a
	// constructor's `throws` list used to join in whatever order that launch produced -
	// the `/* thrown(A | B) */` comments of two `fn new` lines in the corpus reversed
	// between launches. `ConstructorInfo.render` sorts it, as `MethodInfo.render` already did;
	// the source order (`IllegalStateException` first) is deliberately not the sorted one.
	@Test
	public void canConvertConstructorThrowsListToRustInSortedOrder() {
		String java = """
			public class A {
				public A() throws IllegalStateException, IllegalArgumentException { }
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				pub fn new() /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */ -> crate::A {
					let mut self_ = A;
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
