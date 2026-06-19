use std::{
    ffi::OsStr,
    time::{Duration, SystemTime},
};

use fuser::{Errno, FileAttr, FileHandle, FileType, FopenFlags, Generation, INodeNo};

const GENERATION: fuser::Generation = Generation(0);

const DIR_INO: INodeNo = INodeNo::ROOT;
const DIR_ATTR: FileAttr = FileAttr {
    ino: INodeNo::ROOT,
    size: 0,
    blocks: 0,
    atime: SystemTime::UNIX_EPOCH,
    ctime: SystemTime::UNIX_EPOCH,
    mtime: SystemTime::UNIX_EPOCH,
    crtime: SystemTime::UNIX_EPOCH,
    kind: FileType::Directory,
    perm: 0o555, // r-xr-xr-x
    nlink: 1,
    uid: 0,
    gid: 0,
    rdev: 0,
    blksize: 4096,
    flags: 0,
};

const FILE_INO: INodeNo = INodeNo(2);
const FILE_NAME: &str = "file";

const FILE_ATTR: FileAttr = FileAttr {
    ino: FILE_INO,
    size: 1,
    blocks: 0,
    atime: SystemTime::UNIX_EPOCH,
    ctime: SystemTime::UNIX_EPOCH,
    mtime: SystemTime::UNIX_EPOCH,
    crtime: SystemTime::UNIX_EPOCH,
    kind: FileType::RegularFile,
    perm: 0o444, // r--r--r--
    nlink: 1,
    uid: 0,
    gid: 0,
    rdev: 0,
    blksize: 4096,
    flags: 0,
};

struct Fs;

impl fuser::Filesystem for Fs {
    fn lookup(
        &self,
        _req: &fuser::Request,
        parent: INodeNo,
        name: &OsStr,
        reply: fuser::ReplyEntry,
    ) {
        if parent == DIR_INO && name == FILE_NAME {
            reply.entry(&Duration::MAX, &FILE_ATTR, GENERATION);
        } else {
            reply.error(Errno::ENOENT);
        }
    }

    fn getattr(
        &self,
        _req: &fuser::Request,
        ino: INodeNo,
        _fh: Option<fuser::FileHandle>,
        reply: fuser::ReplyAttr,
    ) {
        match ino {
            DIR_INO => reply.attr(&Duration::MAX, &DIR_ATTR),
            FILE_INO => reply.attr(&Duration::MAX, &FILE_ATTR),
            _ => reply.error(Errno::ENOENT),
        }
    }

    fn opendir(
        &self,
        _req: &fuser::Request,
        ino: INodeNo,
        _flags: fuser::OpenFlags,
        reply: fuser::ReplyOpen,
    ) {
        assert_eq!(ino, DIR_INO);
        reply.opened(FileHandle(0), FopenFlags::empty());
    }
    fn releasedir(
        &self,
        _req: &fuser::Request,
        _ino: INodeNo,
        _fh: FileHandle,
        _flags: fuser::OpenFlags,
        reply: fuser::ReplyEmpty,
    ) {
        reply.ok();
    }

    fn readdir(
        &self,
        _req: &fuser::Request,
        ino: INodeNo,
        _fh: FileHandle,
        offset: u64,
        mut reply: fuser::ReplyDirectory,
    ) {
        assert_eq!(ino, DIR_INO);
        if offset == 0 {
            _ = reply.add(FILE_INO, 1, FileType::RegularFile, FILE_NAME);
        }
        reply.ok();
    }

    fn open(
        &self,
        _req: &fuser::Request,
        ino: INodeNo,
        _flags: fuser::OpenFlags,
        reply: fuser::ReplyOpen,
    ) {
        if ino != FILE_INO {
            return reply.error(Errno::EPERM);
        }

        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(1));
            reply.opened(FileHandle(0), FopenFlags::empty());
        });
    }

    fn release(
        &self,
        _req: &fuser::Request,
        ino: INodeNo,
        _fh: FileHandle,
        _flags: fuser::OpenFlags,
        _lock_owner: Option<fuser::LockOwner>,
        _flush: bool,
        reply: fuser::ReplyEmpty,
    ) {
        assert_eq!(ino, FILE_INO);
        reply.ok();
    }

    fn read(
        &self,
        _req: &fuser::Request,
        ino: INodeNo,
        _fh: fuser::FileHandle,
        offset: u64,
        _size: u32,
        _flags: fuser::OpenFlags,
        _lock_owner: Option<fuser::LockOwner>,
        reply: fuser::ReplyData,
    ) {
        assert_eq!(ino, FILE_INO);

        if offset == 0 {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(1));
                reply.data(b"y");
            });
        } else {
            reply.data(&[]);
        }
    }
}

fn main() {
    let mnt_dir = std::env::args().nth(1).expect("missing mountdir argument");
    let mut opts = fuser::Config::default();
    opts.mount_options.extend([
        fuser::MountOption::DefaultPermissions,
        fuser::MountOption::RO,
    ]);
    fuser::mount2(Fs, mnt_dir, &opts).unwrap();
}
