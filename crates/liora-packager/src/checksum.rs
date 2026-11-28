use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

#[cfg(unix)]
use std::fs;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Checksum digest for a packaged or downloaded artifact.
pub struct Checksum {
    /// Checksum algorithm used to produce the digest.
    pub algorithm: &'static str,
    /// Lowercase hexadecimal checksum digest.
    pub hex: String,
}

/// Computes the SHA-256 checksum for a file by streaming its bytes from disk.
pub fn sha256_file(path: &Path) -> io::Result<Checksum> {
    Ok(Checksum {
        algorithm: "sha256",
        hex: hash_file(path)?.finish_hex(),
    })
}

fn hash_file(path: &Path) -> io::Result<Sha256> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher)
}

/// Computes versioned, non-signature integrity for an immutable Unix app bundle.
///
/// Unlike `sha256_file`, this hashes directory, file and relative symlink records,
/// including Unix permission bits. See the crate README for the pinned byte format
/// and excluded metadata. Symlinks must resolve inside the bundle and are not walked.
pub fn sha256_app_bundle(path: &Path) -> io::Result<Checksum> {
    #[cfg(unix)]
    {
        if !fs::symlink_metadata(path)?.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "app bundle must be a directory, not a symlink",
            ));
        }
        let root = fs::canonicalize(path)?;
        let mut hasher = Sha256::new();
        hasher.update(b"liora-app-bundle-v1\0");
        hash_bundle_entry(&root, &root, &mut hasher)?;
        Ok(Checksum {
            algorithm: "sha256-app-bundle-v1",
            hex: hasher.finish_hex(),
        })
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "app bundle integrity requires Unix filesystem metadata",
        ))
    }
}

#[cfg(unix)]
fn hash_bundle_entry(root: &Path, path: &Path, hasher: &mut Sha256) -> io::Result<()> {
    use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};

    let metadata = fs::symlink_metadata(path)?;
    let kind = metadata.file_type();
    let tag = if kind.is_dir() {
        b'd'
    } else if kind.is_file() {
        b'f'
    } else if kind.is_symlink() {
        b'l'
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unsupported app bundle entry: {}", path.display()),
        ));
    };
    hasher.update(&[tag]);
    let relative = path
        .strip_prefix(root)
        .expect("bundle traversal stays below root");
    hash_bundle_bytes(hasher, relative.as_os_str().as_bytes());
    if kind.is_symlink() {
        let target = fs::read_link(path)?;
        if target.is_absolute() || !fs::canonicalize(path)?.starts_with(root) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("app bundle symlink escapes bundle: {}", path.display()),
            ));
        }
        hash_bundle_bytes(hasher, target.as_os_str().as_bytes());
    } else {
        hasher.update(&(metadata.mode() & 0o7777).to_be_bytes());
        if kind.is_file() {
            hasher.update(&hash_file(path)?.finish_hex_bytes());
        } else {
            let mut entries = fs::read_dir(path)?
                .map(|entry| entry.map(|entry| (entry.file_name(), entry)))
                .collect::<io::Result<Vec<_>>>()?;
            entries.sort_unstable_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
            for (_, entry) in entries {
                hash_bundle_entry(root, &entry.path(), hasher)?;
            }
        }
    }
    Ok(())
}

#[cfg(unix)]
fn hash_bundle_bytes(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update(&(bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
}

// Small, dependency-free SHA-256 implementation for packaging checksums. This
// keeps liora-packager lightweight and avoids pulling crypto crates into xtask.
struct Sha256 {
    state: [u32; 8],
    len: u64,
    buffer: [u8; 64],
    buffer_len: usize,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            len: 0,
            buffer: [0; 64],
            buffer_len: 0,
        }
    }

    fn update(&mut self, mut input: &[u8]) {
        self.len = self.len.wrapping_add((input.len() as u64) * 8);
        if self.buffer_len > 0 {
            let to_copy = (64 - self.buffer_len).min(input.len());
            self.buffer[self.buffer_len..self.buffer_len + to_copy]
                .copy_from_slice(&input[..to_copy]);
            self.buffer_len += to_copy;
            input = &input[to_copy..];
            if self.buffer_len == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffer_len = 0;
            }
        }
        while input.len() >= 64 {
            let mut block = [0_u8; 64];
            block.copy_from_slice(&input[..64]);
            self.compress(&block);
            input = &input[64..];
        }
        if !input.is_empty() {
            self.buffer[..input.len()].copy_from_slice(input);
            self.buffer_len = input.len();
        }
    }

    fn finish_hex(self) -> String {
        String::from_utf8(self.finish_hex_bytes().to_vec()).expect("SHA-256 hex is ASCII")
    }

    fn finish_hex_bytes(mut self) -> [u8; 64] {
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;
        if self.buffer_len > 56 {
            for byte in &mut self.buffer[self.buffer_len..] {
                *byte = 0;
            }
            let block = self.buffer;
            self.compress(&block);
            self.buffer_len = 0;
        }
        for byte in &mut self.buffer[self.buffer_len..56] {
            *byte = 0;
        }
        self.buffer[56..].copy_from_slice(&self.len.to_be_bytes());
        let block = self.buffer;
        self.compress(&block);

        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = [0_u8; 64];
        for (word_index, word) in self.state.into_iter().enumerate() {
            for (byte_index, byte) in word.to_be_bytes().into_iter().enumerate() {
                let index = word_index * 8 + byte_index * 2;
                out[index] = HEX[(byte >> 4) as usize];
                out[index + 1] = HEX[(byte & 0x0f) as usize];
            }
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
            0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
            0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
            0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
            0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
            0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
            0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
            0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
            0xc67178f2,
        ];
        let mut w = [0_u32; 64];
        for (i, chunk) in block.chunks_exact(4).enumerate().take(16) {
            w[i] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(unix))]
    #[test]
    fn app_bundle_digest_has_no_non_unix_file_hash_fallback() {
        assert_eq!(
            sha256_app_bundle(Path::new("Sample.app"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
    }

    #[cfg(unix)]
    #[test]
    fn app_bundle_digest_pins_order_modes_contents_and_relative_links() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let root = std::env::temp_dir().join(format!("liora-bundle-digest-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        symlink("file", root.join("link")).unwrap();
        fs::write(root.join("file"), b"abc").unwrap();
        fs::set_permissions(root.join("file"), fs::Permissions::from_mode(0o644)).unwrap();
        fs::create_dir(root.join("empty")).unwrap();
        fs::set_permissions(root.join("empty"), fs::Permissions::from_mode(0o755)).unwrap();
        let original = sha256_app_bundle(&root).unwrap();
        assert_eq!(original.algorithm, "sha256-app-bundle-v1");
        assert_eq!(
            original.hex,
            "356ab24840b6d7ea6bd246351180273098eddd3c0735065d344c61de1dc03d74"
        );
        fs::remove_file(root.join("file")).unwrap();
        fs::write(root.join("file"), b"abc").unwrap();
        fs::set_permissions(root.join("file"), fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(sha256_app_bundle(&root).unwrap(), original);
        fs::write(root.join("file"), b"abd").unwrap();
        assert_ne!(sha256_app_bundle(&root).unwrap(), original);
        fs::write(root.join("file"), b"abc").unwrap();
        fs::set_permissions(root.join("file"), fs::Permissions::from_mode(0o755)).unwrap();
        assert_ne!(sha256_app_bundle(&root).unwrap(), original);
        fs::set_permissions(root.join("file"), fs::Permissions::from_mode(0o644)).unwrap();
        fs::remove_file(root.join("link")).unwrap();
        symlink("./file", root.join("link")).unwrap();
        assert_ne!(sha256_app_bundle(&root).unwrap(), original);
        fs::remove_file(root.join("link")).unwrap();
        symlink("file", root.join("link")).unwrap();
        fs::remove_dir(root.join("empty")).unwrap();
        assert_ne!(sha256_app_bundle(&root).unwrap(), original);
        fs::write(root.join(".hidden"), b"hidden").unwrap();
        let with_hidden = sha256_app_bundle(&root).unwrap();
        fs::remove_file(root.join(".hidden")).unwrap();
        assert_ne!(sha256_app_bundle(&root).unwrap(), with_hidden);
        fs::rename(root.join("file"), root.join("renamed")).unwrap();
        fs::remove_file(root.join("link")).unwrap();
        symlink("renamed", root.join("link")).unwrap();
        assert_ne!(sha256_app_bundle(&root).unwrap(), original);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn app_bundle_digest_supports_framework_links_and_rejects_unsafe_entries() {
        use std::os::unix::{fs::symlink, net::UnixListener};

        let root = std::env::temp_dir().join(format!("liora-bundle-links-{}", std::process::id()));
        let bundle = root.join("Sample.app");
        let framework = bundle.join("Contents/Frameworks/Sample.framework");
        fs::create_dir_all(framework.join("Versions/A/Resources")).unwrap();
        fs::write(framework.join("Versions/A/Sample"), b"framework").unwrap();
        symlink("A", framework.join("Versions/Current")).unwrap();
        symlink("Versions/Current/Sample", framework.join("Sample")).unwrap();
        symlink("Versions/Current/Resources", framework.join("Resources")).unwrap();
        let original = sha256_app_bundle(&bundle).unwrap();
        let moved = root.join("Renamed.app");
        fs::rename(&bundle, &moved).unwrap();
        assert_eq!(sha256_app_bundle(&moved).unwrap(), original);
        symlink("Renamed.app", root.join("alias.app")).unwrap();
        assert!(sha256_app_bundle(&root.join("alias.app")).is_err());
        fs::write(root.join("outside"), b"outside").unwrap();
        for target in ["../outside", "missing", "bad"] {
            symlink(target, moved.join("bad")).unwrap();
            assert!(sha256_app_bundle(&moved).is_err(), "accepted {target}");
            fs::remove_file(moved.join("bad")).unwrap();
        }
        symlink(root.join("outside"), moved.join("bad")).unwrap();
        assert!(sha256_app_bundle(&moved).is_err());
        fs::remove_file(moved.join("bad")).unwrap();
        let listener = UnixListener::bind(moved.join("socket")).unwrap();
        assert!(sha256_app_bundle(&moved).is_err());
        drop(listener);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sha256_matches_known_empty_and_abc_vectors() {
        let mut hasher = Sha256::new();
        assert_eq!(
            hasher.finish_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );

        hasher = Sha256::new();
        hasher.update(b"abc");
        assert_eq!(
            hasher.finish_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
