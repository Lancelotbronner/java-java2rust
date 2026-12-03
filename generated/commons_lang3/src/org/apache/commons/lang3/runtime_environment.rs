use java::io::IOException;
use java::nio::charset::Charset;
use java::nio::file::Files;
use java::nio::file::Paths;
use java::util::Arrays;

/// Helps query the runtime environment.
/// @since 3.15.0
pub struct RuntimeEnvironment;

impl RuntimeEnvironment {
	fn file_exists(path: &java::lang::String) -> bool {
		return Files::exists(&Paths::get(path));
	}

	/// Tests whether we are running in a container like Docker or Podman.
	/// <p>
	/// <em>The following may change if we find better detection logic.</em>
	/// </p>
	/// <p>
	/// We roughly follow the logic in SystemD:
	/// </p>
	/// <p>
	/// <a href=
	/// "https://github.com/systemd/systemd/blob/0747e3b60eb4496ee122066c844210ce818d76d9/src/basic/virt.c#L692">https://github.com/systemd/systemd/blob/0747e3b60eb4496ee122066c844210ce818d76d9/src/basic/virt.c#L692</a>
	/// </p>
	/// <p>
	/// We check the `container` environment variable of process 1:
	/// </p>
	/// <ol>
	/// <li>If the variable is empty, we return false. This includes the case, where the container developer wants to hide the fact that the application runs in
	/// a container.</li>
	/// <li>If the variable is not empty, we return true.</li>
	/// <li>If the variable is absent, we continue.</li>
	/// <li>We check files in the container. According to SystemD:/
	/// <ol>
	/// <li>/.dockerenv is used by Docker.</li>
	/// <li>/run/.containerenv is used by PodMan.</li>
	/// </ol>
	/// </li>
	/// </ol>
	/// @return whether we are running in a container like Docker or Podman. Never null.
	/// @see <a href="https://github.com/systemd/systemd/blob/0747e3b60eb4496ee122066c844210ce818d76d9/src/basic/virt.c#L692">SystemD virt.c</a>
	pub fn in_container() -> java::lang::Boolean {
		return crate::org::apache::commons::lang3::runtime_environment::RuntimeEnvironment::in_container(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Tests whether we are running in a container like Docker or Podman.
	/// <p>
	/// <em>The following may change if we find better detection logic.</em>
	/// </p>
	/// <p>
	/// We roughly follow the logic in SystemD:
	/// </p>
	/// <p>
	/// <a href=
	/// "https://github.com/systemd/systemd/blob/0747e3b60eb4496ee122066c844210ce818d76d9/src/basic/virt.c#L692">https://github.com/systemd/systemd/blob/0747e3b60eb4496ee122066c844210ce818d76d9/src/basic/virt.c#L692</a>
	/// </p>
	/// <p>
	/// We check the `container` environment variable of process 1:
	/// </p>
	/// <ol>
	/// <li>If the variable is empty, we return false. This includes the case, where the container developer wants to hide the fact that the application runs in
	/// a container.</li>
	/// <li>If the variable is not empty, we return true.</li>
	/// <li>If the variable is absent, we continue.</li>
	/// <li>We check files in the container. According to SystemD:/
	/// <ol>
	/// <li>/.dockerenv is used by Docker.</li>
	/// <li>/run/.containerenv is used by PodMan.</li>
	/// </ol>
	/// </li>
	/// </ol>
	/// @return Whether we are running in a container like Docker or Podman.
	/// @see <a href="https://github.com/systemd/systemd/blob/0747e3b60eb4496ee122066c844210ce818d76d9/src/basic/virt.c#L692">SystemD virt.c</a>
	fn in_container(dir_prefix: &java::lang::String) -> bool {
		/* final */ let value: String = crate::org::apache::commons::lang3::runtime_environment::RuntimeEnvironment::read_file(dir_prefix + "/proc/1/environ", "container");
		if value != null {
			return !value.isEmpty();
		}
		return crate::org::apache::commons::lang3::runtime_environment::RuntimeEnvironment::file_exists(dir_prefix + "/.dockerenv") || crate::org::apache::commons::lang3::runtime_environment::RuntimeEnvironment::file_exists(dir_prefix + "/run/.containerenv");
	}

	/// Tests whether the {@code /proc/N/environ} file at the given path string contains a specific line prefix.
	/// @param envVarFile The path to a /proc/N/environ file.
	/// @param key        The env var key to find.
	/// @return value The env var value or null.
	fn read_file(env_var_file: &java::lang::String, key: &java::lang::String) -> java::lang::String {
		let r0 = 'try0: {
			/* final */ let bytes: [i8; _] = Files::readAllBytes(&Paths::get(env_var_file));
			/* final */ let content: String = String::new(bytes, &Charset::defaultCharset());
			// Split by null byte character
			/* final */ let lines: [String; _] = content.split(&String::valueOf(crate::org::apache::commons::lang3::char_utils::CharUtils::NUL));
			/* final */ let prefix: String = key + "=";
			// @formatter:off
			return Arrays::stream(lines).filter(|line| line.startsWith(prefix)).map(|line| line.split("=", 2)).map(|key_value| key_value[1]).findFirst().orElse(null);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				// @formatter:off
				return Arrays::stream(lines).filter(|line| line.startsWith(prefix)).map(|line| line.split("=", 2)).map(|key_value| key_value[1]).findFirst().orElse(null);
			}
		}
	}

	pub fn new() -> crate::org::apache::commons::lang3::runtime_environment::RuntimeEnvironment {
		let mut self_ = RuntimeEnvironment;
	// empty
		self_
	}
}