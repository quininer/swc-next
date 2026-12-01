use swc_next_allocator::{Allocator, hash_map::HashMap as ArenaHashMap, vec::ArenaVec, wtf8::Wtf8};

use crate::{AstUtf8, AstWtf8};

pub(crate) struct StringPool<'a> {
    allocator: &'a Allocator,
    pub(crate) source: &'a str,
    extra: ArenaVec<'a, u8>,
    dedup: ArenaHashMap<'a, ArenaVec<'a, u8>, (u32, u32)>,
}

impl<'a> StringPool<'a> {
    pub fn new_in(allocator: &'a Allocator, source: &'a str) -> Self {
        assert!(source.len() <= u32::MAX as usize);
        Self {
            source,
            allocator,
            extra: ArenaVec::new_in(allocator),
            dedup: ArenaHashMap::new_in(allocator),
        }
    }

    #[inline]
    pub fn get_utf8(&self, id: AstUtf8) -> &'a str {
        // SAFETY: `AstUtf8` is guaranteed to reference valid UTF-8.
        unsafe { std::str::from_utf8_unchecked(self.get_bytes(id.start, id.end)) }
    }

    #[inline]
    pub fn get_wtf8(&self, id: AstWtf8) -> &'a Wtf8 {
        // SAFETY: `AstWtf8` is guaranteed to reference valid WTF-8.
        unsafe { Wtf8::from_bytes_unchecked(self.get_bytes(id.start, id.end)) }
    }

    #[inline]
    fn get_bytes(&self, start: u32, end: u32) -> &'a [u8] {
        debug_assert!(end >= start);
        if start == end {
            return b"";
        }
        let source_len = self.source.len() as u32;
        if start < source_len {
            debug_assert!(end <= source_len);
            // SAFETY: Ast's handle invariants guarantee an ordered, in-bounds
            // range within this source.
            unsafe {
                self.source
                    .as_bytes()
                    .get_unchecked(start as usize..end as usize)
            }
        } else {
            let start = (start - source_len) as usize;
            let end = (end - source_len) as usize;
            assert!(start <= end && end <= self.extra.len());
            // SAFETY: The checked range contains initialized bytes. `extra` is
            // private and only appended to, so existing bytes are never changed.
            // ArenaVec's RawVec allocates and copies when growing, without
            // freeing the old buffer; dropping it does not free the buffer either.
            // Thus this allocation and its bytes remain valid for the allocator's
            // lifetime, even after StringPool is dropped or grows. Use the raw
            // buffer pointer so this reference is not derived from a temporary
            // slice borrow of the vector.
            unsafe { std::slice::from_raw_parts(self.extra.as_ptr().add(start), end - start) }
        }
    }

    #[cfg(target_endian = "big")]
    pub(crate) fn initialize_extra(&mut self, bytes: &[u8]) {
        assert!(self.extra.is_empty());
        self.extra.extend_from_slice_copy(bytes);
    }

    /// # Safety
    ///
    /// This pool must only be accessed immutably after initialization.
    #[cfg(target_endian = "little")]
    pub(crate) unsafe fn borrow_extra(&mut self, bytes: &'a [u8]) {
        assert!(self.extra.is_empty());
        // SAFETY: The caller prevents mutation of the borrowed storage.
        self.extra = unsafe { ArenaVec::from_borrowed_slice_in(bytes, self.allocator) };
    }

    pub(crate) fn extra_bytes(&self) -> &[u8] {
        &self.extra
    }

    #[cfg(all(feature = "wasm_plugin", target_endian = "little"))]
    pub(crate) fn replace_extra_bytes(&mut self, bytes: &[u8]) {
        if let Some(suffix) = bytes.strip_prefix(self.extra.as_slice()) {
            self.extra.extend_from_slice_copy(suffix);
        } else {
            // References previously returned by get_bytes may still be alive.
            let mut extra = ArenaVec::with_capacity_in(bytes.len(), self.allocator);
            extra.extend_from_slice_copy(bytes);
            self.extra = extra;
            self.dedup.clear();
        }
    }

    #[cfg(all(feature = "wasm_plugin", target_endian = "little"))]
    pub(crate) fn set_plugin_extra(&mut self, bytes: ArenaVec<'a, u8>) {
        debug_assert!(self.extra.is_empty());
        self.extra = bytes;
    }

    #[cfg(feature = "internal_ffi2")]
    pub(crate) fn extend_extra(&mut self, bytes: &[u8]) {
        self.extra.extend_from_slice(bytes);
    }

    #[inline]
    pub fn add_utf8(&mut self, text: &str) -> AstUtf8 {
        let (start, end) = self.add_bytes(text.as_bytes());
        AstUtf8 { start, end }
    }

    #[inline]
    pub fn add_wtf8(&mut self, text: &Wtf8) -> AstWtf8 {
        let (start, end) = self.add_bytes(text.as_bytes());
        AstWtf8 { start, end }
    }

    fn add_bytes(&mut self, text: &[u8]) -> (u32, u32) {
        if text.is_empty() {
            return (0, 0);
        }
        if let Some(&id) = self.dedup.get(text) {
            return id;
        }
        let start = self
            .source
            .len()
            .checked_add(self.extra.len())
            .expect("string pool offset overflow");
        let end = start
            .checked_add(text.len())
            .expect("string pool offset overflow");
        assert!(end <= u32::MAX as usize, "string pool exceeds u32 range");
        self.extra.extend_from_slice(text);

        let id = (start as u32, end as u32);
        let mut key = ArenaVec::with_capacity_in(text.len(), self.allocator);
        key.extend_from_slice(text);
        self.dedup.insert(key, id);
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ast;

    #[test]
    fn string_lifetimes() {
        let allocator = Allocator::new();
        let (source, first, large, last, surrogate) = {
            let source = "source";
            // SAFETY: All handles used below belong to this AST and remain valid.
            let mut ast = unsafe { Ast::new(source, &allocator) };
            // SAFETY: The range covers the entire ASCII source.
            let source = ast.get_utf8(unsafe { AstUtf8::from_source_range(source, 0, 6) });
            let first = ast.add_utf8("first");
            let first = ast.get_utf8(first);
            let large = ast.add_utf8(&"x".repeat(4096));
            let large = ast.get_utf8(large);
            let copy = ast.add_utf8(first);
            assert_eq!(ast.get_utf8(copy), first);
            let prefix = ast.add_utf8(&first[..2]);
            assert_eq!(ast.get_utf8(prefix), "fi");
            assert_eq!(first, "first");
            assert_eq!(large.len(), 4096);

            // SAFETY: ED A0 80 encodes a lone high surrogate, valid in WTF-8.
            let surrogate = unsafe { Wtf8::from_bytes_unchecked(b"\xed\xa0\x80") };
            let surrogate = ast.add_wtf8(surrogate);
            let surrogate = ast.get_wtf8(surrogate);
            let larger = ast.add_utf8(&"y".repeat(16384));
            assert_eq!(ast.get_utf8(larger).len(), 16384);

            let last = ast.add_utf8("last");
            let last = ast.get_utf8(last);
            (source, first, large, last, surrogate)
        };
        assert_eq!(source, "source");
        assert_eq!(first, "first");
        assert_eq!(large.as_bytes()[4095], b'x');
        assert_eq!(last, "last");
        assert_eq!(surrogate.as_bytes(), b"\xed\xa0\x80");
    }
}
