use super::*;

#[test]
fn workspace_create_args_keep_path_whole() {
    let got = workspace_create(Path::new(r"C:\Users\sebas\My Projects\Ñandú"), "Ñandú");
    assert_eq!(
        got,
        [
            "--session",
            "aesir",
            "workspace",
            "create",
            "--cwd",
            r"C:\Users\sebas\My Projects\Ñandú",
            "--label",
            "Ñandú",
            "--no-focus"
        ]
    );
}

#[test]
fn agent_start_args() {
    assert_eq!(
        agent_start("api", "w1:p1"),
        [
            "--session", "aesir", "agent", "start", "api", "--kind", "claude", "--pane", "w1:p1"
        ]
    );
}

#[test]
fn every_args_list_uses_aesir_session() {
    let lists = [
        version(),
        server_status(),
        server_start(),
        workspace_create(Path::new("/x"), "x"),
        agent_start("a", "p"),
    ];
    for l in lists {
        assert_eq!(&l[..2], ["--session", "aesir"], "{l:?}");
    }
}

#[test]
fn simple_lists() {
    assert_eq!(version(), ["--session", "aesir", "--version"]);
    assert_eq!(server_status(), ["--session", "aesir", "status", "server", "--json"]);
    assert_eq!(server_start(), ["--session", "aesir", "server"]);
}
