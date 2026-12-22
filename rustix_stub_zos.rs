//! Minimal z/OS stub of the rustix crate. Provides only the surface used
//! by gix-index (fs::Stat with the git-style field names, lstat, fstat),
//! implemented on top of std::fs::Metadata. Nanosecond fields are always
//! 0 (z/OS stat has no nanosecond precision) - this is conservative and
//! only affects racy-git detection granularity.
pub mod fs {
    use std::io;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    #[derive(Debug, Clone, Copy)]
    pub struct Stat {
        pub st_mode: u32,
        pub st_size: i64,
        pub st_dev: u64,
        pub st_ino: u64,
        pub st_uid: u32,
        pub st_gid: u32,
        pub st_mtime: i64,
        pub st_mtime_nsec: i32,
        pub st_ctime: i64,
        pub st_ctime_nsec: i32,
    }

    fn to_stat(m: &std::fs::Metadata) -> Stat {
        Stat {
            st_mode: m.mode(),
            st_size: m.size() as i64,
            st_dev: m.dev(),
            st_ino: m.ino(),
            st_uid: m.uid(),
            st_gid: m.gid(),
            st_mtime: m.mtime(),
            st_mtime_nsec: 0,
            st_ctime: m.ctime(),
            st_ctime_nsec: 0,
        }
    }

    pub fn lstat(path: &Path) -> io::Result<Stat> {
        path.symlink_metadata().map(|m| to_stat(&m))
    }

    pub fn fstat(file: &std::fs::File) -> io::Result<Stat> {
        file.metadata().map(|m| to_stat(&m))
    }
}
