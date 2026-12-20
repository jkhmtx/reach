#[derive(Debug, Clone)]
pub enum Node {
    Ok(std::path::PathBuf),
    // ErrParse(std::path::PathBuf),
}

impl Node {
    pub fn as_path(&self) -> &std::path::Path {
        match self {
            Node::Ok(path_buf) => path_buf,
        }
    }
}

impl From<std::path::PathBuf> for Node {
    fn from(path: std::path::PathBuf) -> Self {
        Node::Ok(path)
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ok(a), Self::Ok(b)) => a == b,
        }
    }
}

impl Eq for Node {}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let [a, b] = [self, other].map(|node| node.as_path().as_os_str());
        a.cmp(b)
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::os::unix::ffi::OsStrExt as _;

        match self {
            Node::Ok(path_buf) => {
                for chunk in path_buf.as_os_str().as_bytes().utf8_chunks() {
                    f.write_str(chunk.valid())?;

                    for byte in chunk.invalid() {
                        write!(f, "\\x{:02x}", byte)?;
                    }
                }
                Ok(())
            }
        }
    }
}
