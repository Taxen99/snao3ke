use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};

pub trait HashedExt {
    fn hashed(self) -> u64;
}
impl<T> HashedExt for &T
where
    T: Hash,
{
    // TODO: quick and dirty solution! this is really scuffed
    fn hashed(self) -> u64 {
        let mut s = DefaultHasher::new();
        self.hash(&mut s);
        s.finish()
    }
}

pub trait PathExt {
    fn read_dir_recurse(&self, cb: &mut dyn FnMut(&Path));
}
impl PathExt for Path {
    fn read_dir_recurse(&self, cb: &mut dyn FnMut(&Path)) {
        for entry in self.read_dir().unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                entry.path().read_dir_recurse(cb);
            } else {
                assert!(entry.file_type().unwrap().is_file());
                cb(&entry.path());
            }
        }
    }
}
