use rustree_shared::{validate_username, GameVersion};
use std::{
    fs,
    io,
    path::PathBuf,
    process::{Child, Command, Stdio},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub fn client_binary_path() -> io::Result<PathBuf> {
    let launcher = std::env::current_exe()?;
    let directory = launcher.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "No se encontró la carpeta del launcher.",
        )
    })?;

    let binary_name = if cfg!(target_os = "windows") {
        "rustree-client.exe"
    } else {
        "rustree-client"
    };

    Ok(directory.join(binary_name))
}

pub fn launch_client(
    version: &GameVersion,
    username: &str,
    account: &str,
    loader: &str,
) -> io::Result<Child> {
    if account == "offline" {
        validate_username(username)
            .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))?;
    }

    let client = client_binary_path()?;
    let data_dir = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("RusTree");

    let logs_dir = data_dir.join("logs");
    fs::create_dir_all(&logs_dir)?;

    let stdout = fs::File::create(logs_dir.join("client.log"))?;
    let stderr = stdout.try_clone()?;

    let mut command = Command::new(client);
    command
        .arg("--version")
        .arg(version.id())
        .arg("--username")
        .arg(username)
        .arg("--account")
        .arg(account)
        .arg("--loader")
        .arg(loader)
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));

    #[cfg(target_os = "windows")]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

    command.spawn()
}
