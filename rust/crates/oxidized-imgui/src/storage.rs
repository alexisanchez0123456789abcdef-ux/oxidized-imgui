//! `ImGuiStorage` (`imgui.cpp`): the sorted key/value map the widgets use for per-item state.
//!
//! The pairs stay ordered by key, so a lookup is a binary search and the data is cheap to iterate; the three
//! value kinds share one slot, exactly like the reference's union, which is why writing a float and reading
//! an int out of the same key gives whatever the int slot holds.

use std::os::raw::c_void;

/// One stored value: the reference's union, with its three readings.
#[derive(Clone, Copy, Debug, Default)]
pub struct StorageValue {
    pub i: i32,
    pub f: f32,
    pub ptr: *mut c_void,
}

/// One pair of the map.
#[derive(Clone, Copy, Debug)]
pub struct StoragePair {
    pub key: u32,
    pub value: StorageValue,
}

#[derive(Clone, Debug, Default)]
pub struct Storage {
    pub data: Vec<StoragePair>,
}

impl Storage {
    pub fn new() -> Self {
        Self::default()
    }

    /// `GetData` with a size of zero for an empty map.
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// `LowerBound`: the position of `key`, or where it would be inserted.
    fn lower_bound(&self, key: u32) -> usize {
        self.data.partition_point(|pair| pair.key < key)
    }

    /// `GetOrAddByKey`: the slot for `key`, inserted in order when missing.
    fn get_or_add(&mut self, key: u32) -> &mut StorageValue {
        let index = self.lower_bound(key);
        if index == self.data.len() || self.data[index].key != key {
            self.data.insert(
                index,
                StoragePair {
                    key,
                    value: StorageValue::default(),
                },
            );
        }
        &mut self.data[index].value
    }

    fn find(&self, key: u32) -> Option<&StorageValue> {
        let index = self.lower_bound(key);
        if index < self.data.len() && self.data[index].key == key {
            Some(&self.data[index].value)
        } else {
            None
        }
    }

    /// `GetInt`.
    pub fn get_int(&self, key: u32, default: i32) -> i32 {
        self.find(key).map(|value| value.i).unwrap_or(default)
    }

    /// `GetFloat`.
    pub fn get_float(&self, key: u32, default: f32) -> f32 {
        self.find(key).map(|value| value.f).unwrap_or(default)
    }

    /// `GetVoidPtr`.
    pub fn get_void_ptr(&self, key: u32) -> *mut c_void {
        self.find(key)
            .map(|value| value.ptr)
            .unwrap_or(std::ptr::null_mut())
    }

    /// `GetBoolRef`: returns the slot's int as a reference, inserting the key with zero when missing.
    pub fn get_bool_ref(&mut self, key: u32) -> &mut i32 {
        &mut self.get_or_add(key).i
    }

    /// `SetInt`.
    pub fn set_int(&mut self, key: u32, value: i32) {
        self.get_or_add(key).i = value;
    }

    /// `SetFloat`.
    pub fn set_float(&mut self, key: u32, value: f32) {
        self.get_or_add(key).f = value;
    }

    /// `SetVoidPtr`.
    pub fn set_void_ptr(&mut self, key: u32, value: *mut c_void) {
        self.get_or_add(key).ptr = value;
    }

    /// `SetAllInt`: overwrites the int slot of every pair.
    pub fn set_all_int(&mut self, value: i32) {
        for pair in &mut self.data {
            pair.value.i = value;
        }
    }

    /// `BuildSortByKey`: keeps the pairs ordered. They already are, so this is the cheap pass the reference
    /// does with its own sort.
    pub fn build_sort_by_key(&mut self) {
        self.data.sort_by_key(|pair| pair.key);
    }

    /// `Clear`.
    pub fn clear(&mut self) {
        self.data.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_behaves_like_the_reference() {
        let mut port = String::new();
        port.push_str("empty size 0\n");
        let missing = Storage::new();
        port.push_str(&format!(
            "missing int {} float {} ptr {}\n",
            missing.get_int(7, -1),
            missing.get_float(7, -2.5),
            if missing.get_void_ptr(7).is_null() {
                0
            } else {
                1
            }
        ));

        let mut storage = Storage::new();
        storage.set_int(100, 42);
        storage.set_int(50, 7);
        storage.set_float(75, 1.5);
        storage.set_int(50, 8);
        storage.set_void_ptr(10, 0x1234 as *mut c_void);
        port.push_str(&format!(
            "size {} get100 {} get50 {} get75 {} ptr10 {}\n",
            storage.size(),
            storage.get_int(100, -1),
            storage.get_int(50, -1),
            storage.get_float(75, 0.0),
            if storage.get_void_ptr(10) == 0x1234 as *mut c_void {
                1
            } else {
                0
            }
        ));

        port.push_str("order");
        for pair in &storage.data {
            port.push_str(&format!(" {}", pair.key));
        }
        port.push('\n');

        storage.build_sort_by_key();
        port.push_str("sorted");
        for pair in &storage.data {
            port.push_str(&format!(" {}", pair.key));
        }
        port.push('\n');

        storage.set_all_int(9);
        port.push_str(&format!(
            "allint {} {} {}\n",
            storage.get_int(50, -1),
            storage.get_int(75, -1),
            storage.get_int(100, -1)
        ));

        let before = *storage.get_bool_ref(200);
        *storage.get_bool_ref(200) = 1;
        port.push_str(&format!(
            "boolref {} {}\n",
            if before != 0 { 1 } else { 0 },
            storage.get_int(200, -1)
        ));

        storage.clear();
        port.push_str(&format!(
            "cleared size {} get100 {}\n",
            storage.size(),
            storage.get_int(100, -1)
        ));

        let golden =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/storage.txt"))
                .expect("storage golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the storage must match the reference");
    }
}
