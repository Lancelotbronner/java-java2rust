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
		String expected = """
			struct A;

			impl A {
				fn risky(&self) {
					let r0 = 'try0: {
						System::out.println("trying");
						break 'try0 Ok(());
					};
					match r0 {
						Err(e @ Exception) => {
							System::out.println("error");
						},
						Err(e) => Err(e)?,
						Ok => (),
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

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
							Err(e @ IllegalArgumentExceptionIllegalStateException | ) => {
								System::out.println(e);
							},
							Err(e @ Exception) => {
								System::out.println(e);
							},
							Err(e) => Err(e)?,
							Ok => (),
						}
						System::out.println("end");

					}
				}""");
	}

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
								Err(e @ IllegalStateException) => {
									break 'try0 Err(e);
								},
								Err(e) => Err(e)?,
								Ok => (),
							}
							break 'try0 Ok(());
						};
						match r0 {
							Err(e @ IllegalStateException) => {
								System::out.println(e);
							},
							Err(e) => Err(e)?,
							Ok => (),
						}
					}
				}""");
	}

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
							(let c: java.io.StringWriter = java.io.StringWriter::new()) System::out.println("x");
							break 'try0 Ok(());
						};
						match r0 {
							Err(e) => Err(e)?,
							Ok => (),
						}
					}
				}""");
	}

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
						return Err(java.io.IOException::new("io"));
					}

					fn n(&self) /* thrown(java.lang.IllegalStateException) */ {
						return Err(IllegalStateException::new("ise"));
					}
				}""");
	}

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
					Err(e @ RuntimeExceptionError | ) => {
						return 2;
					},
					Err(e) => Err(e)?,
					Ok => (),
				}
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}
	@Test
	public void canConvertMultipleResourcesToRust() {
		String java = """
		public class A {
			int m() {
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
					(let in: java.io.Reader = java.io.StringReader::new("a");
						let out: java.io.Writer = java.io.StringWriter::new()) out.write(&in.toString());
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) => Err(e)?,
					Ok => (),
				}
				return 1;
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}
	@Test
	public void canConvertAutoCloseableLocalToRust() {
		String java = """
		public class A {
			int n() throws Exception {
				try (var r = new java.io.StringReader("b")) {
					r.read();
				}
			}
		}
		""";
		String expected = """
		pub struct A;
		
		impl A {
			fn n(&self) /* thrown(java.lang.Exception) */ -> i32 {
				let r0 = 'try0: {
					(let r: /* VarTypevar
					*/  = java.io.StringReader::new("b")) r.read();
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) => Err(e)?,
					Ok => (),
				}
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}
}
