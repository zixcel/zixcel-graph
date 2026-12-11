use lbug::{Connection, Database};
use std::{
    error::Error,
    io::{self, BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(super) fn child(path: &Path, commit: bool) -> Result<()> {
    let db = Database::new(path, super::config().auto_checkpoint(false))?;
    let writer = Connection::new(&db)?;
    writer.query("BEGIN TRANSACTION")?;
    writer.query("CREATE (:Vertex {id: 'written'})")?;
    writer.query("CREATE (:Revision {id: 'receipt'})")?;
    if commit {
        writer.query("COMMIT")?;
    }
    println!("barrier");
    io::stdout().flush()?;
    loop {
        thread::park();
    }
}

pub(super) fn exercise(path: &Path) -> Result<()> {
    for mode in ["pending", "committed"] {
        let path = path.with_extension(format!("{mode}.lbdb"));
        assert!(!path.exists());
        {
            let db = Database::new(&path, super::config())?;
            let connection = Connection::new(&db)?;
            connection.query("CREATE NODE TABLE Vertex(id STRING, PRIMARY KEY(id))")?;
            connection.query("CREATE NODE TABLE Revision(id STRING, PRIMARY KEY(id))")?;
            connection.query("CHECKPOINT")?;
        }

        let mut child = Command::new(std::env::current_exe()?)
            .arg(&path)
            .arg(mode)
            .stdout(Stdio::piped())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| io::Error::other("missing stdout"))?;
        let (send, receive) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            let read = BufReader::new(stdout).read_line(&mut line);
            let _ = send.send(read.map(|_| line));
        });
        let reply = receive.recv_timeout(Duration::from_secs(20));
        let kill = child.kill();
        child.wait()?;
        let line = reply??;
        assert_eq!(line.trim(), "barrier");
        kill?;

        let db = Database::new(&path, super::config())?;
        let reader = Connection::new(&db)?;
        let expected = if mode == "committed" { 1 } else { 0 };
        assert_eq!(super::count(&reader, "MATCH (v:Vertex) RETURN count(v)")?, expected);
        assert_eq!(super::count(&reader, "MATCH (r:Revision) RETURN count(r)")?, expected);
    }
    println!("process termination before and after commit preserves atomic recovery");
    Ok(())
}
