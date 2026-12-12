//! Byte-preserving mount field decoding and network mount classification.

#![forbid(unsafe_code)]

/// Decodes backslash followed by a three-digit octal byte in a Linux mount field.
///
/// Incomplete escapes, non-octal digits, and octal values above 377 are copied
/// verbatim. Each escape is decoded once. The result can contain non-UTF-8 bytes.
pub fn decode_mount_field(mut field: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(field.len());
    while let Some((&byte, rest)) = field.split_first() {
        match field {
            [
                b'\\',
                high @ b'0'..=b'3',
                middle @ b'0'..=b'7',
                low @ b'0'..=b'7',
                remaining @ ..,
            ] => {
                decoded.push((high - b'0') * 64 + (middle - b'0') * 8 + (low - b'0'));
                field = remaining;
            }
            _ => {
                decoded.push(byte);
                field = rest;
            }
        }
    }
    decoded
}

/// Recognizes known network filesystem types, including their FUSE forms.
///
/// Callers can combine this check with platform-specific flags or source fields.
pub fn is_network_filesystem(filesystem: &[u8]) -> bool {
    matches!(
        filesystem.strip_prefix(b"fuse.").unwrap_or(filesystem),
        b"nfs"
            | b"nfs4"
            | b"cifs"
            | b"smbfs"
            | b"smb3"
            | b"smbnetfs"
            | b"afpfs"
            | b"sshfs"
            | b"davfs"
            | b"davfs2"
            | b"webdav"
            | b"curlftpfs"
            | b"rclone"
            | b"s3fs"
            | b"gcsfuse"
            | b"ceph"
            | b"glusterfs"
            | b"afs"
            | b"coda"
            | b"lustre"
            | b"orangefs"
    )
}

/// Classifies a Linux mount using its filesystem type and raw mountinfo source.
///
/// Shared Windows paths can be exposed through 9p or DrvFS. Generic FUSE
/// mounts can identify remote backends through their source prefix.
pub fn is_network_linux_mount(filesystem: &[u8], source: &[u8]) -> bool {
    let windows_share = matches!(filesystem, b"9p" | b"drvfs")
        && (source.starts_with(b"//") || source.starts_with(b"\\134\\134"));
    let fuse_share = filesystem == b"fuse"
        && [b"sshfs#".as_slice(), b"curlftpfs#", b"davfs#"]
            .iter()
            .any(|prefix| source.starts_with(prefix));

    is_network_filesystem(filesystem) || windows_share || fuse_share
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_octal_bytes_once_and_preserves_non_utf8() {
        assert_eq!(
            decode_mount_field(b"/media/a\\040b\\011c\\012d\\134e\\377\xfe"),
            b"/media/a b\tc\nd\\e\xff\xfe",
        );
        assert_eq!(decode_mount_field(b"\\134040"), b"\\040");
        assert_eq!(decode_mount_field(b"\\000\\001"), b"\0\x01");
        assert!(decode_mount_field(b"").is_empty());
    }

    #[test]
    fn preserves_malformed_octal_escapes() {
        assert_eq!(
            decode_mount_field(b"bad\\400\\777\\999\\08x\\04\\040\\"),
            b"bad\\400\\777\\999\\08x\\04 \\",
        );
    }

    #[test]
    fn recognizes_remote_filesystems_and_their_fuse_forms() {
        let remote_types: &[&[u8]] = &[b"nfs4", b"cifs", b"smbfs", b"sshfs", b"s3fs", b"ceph"];
        for filesystem in remote_types {
            assert!(is_network_filesystem(filesystem));
            let fuse_type = [b"fuse.".as_slice(), filesystem].concat();
            assert!(is_network_filesystem(&fuse_type));
        }
        let other_types: &[&[u8]] = &[
            b"ext4",
            b"apfs",
            b"btrfs",
            b"fuse",
            b"fuse.portal",
            b"fuse.gvfsd-fuse",
            b"9p",
            b"drvfs",
            b"NFS",
        ];
        for filesystem in other_types {
            assert!(!is_network_filesystem(filesystem));
        }
    }

    #[test]
    fn distinguishes_linux_shares_from_local_mount_sources() {
        let network_mounts: &[(&[u8], &[u8])] = &[
            (b"nfs", b"host:/share"),
            (b"fuse.sshfs", b"user@host:/"),
            (b"fuse", b"sshfs#user@host:/"),
            (b"fuse", b"curlftpfs#host"),
            (b"fuse", b"davfs#host"),
            (b"9p", b"\\134\\134host\\134share"),
            (b"drvfs", b"//host/share"),
        ];
        for &(filesystem, source) in network_mounts {
            assert!(is_network_linux_mount(filesystem, source));
        }
        let other_mounts: &[(&[u8], &[u8])] = &[
            (b"9p", b"C:\\134"),
            (b"drvfs", b"D:\\134"),
            (b"fuse", b"/dev/sda1"),
            (b"fuse", b"sshfs-helper"),
            (b"ext4", b"//host/share"),
        ];
        for &(filesystem, source) in other_mounts {
            assert!(!is_network_linux_mount(filesystem, source));
        }
    }
}
