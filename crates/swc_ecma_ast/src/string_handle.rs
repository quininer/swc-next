macro_rules! define_ast_string {
    ($name:ident) => {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        pub struct $name {
            pub(crate) start: u32,
            pub(crate) end: u32,
        }

        impl $name {
            pub const EMPTY: Self = Self { start: 0, end: 0 };

            /// Returns a string handle for the given source range.
            ///
            /// # Safety
            ///
            /// `start <= end <= source.len()` must hold, and both offsets must
            /// be UTF-8 character boundaries. The handle must only be used with
            /// an AST whose source is `source`.
            #[inline]
            pub unsafe fn from_source_range(source: &str, start: u32, end: u32) -> Self {
                debug_assert!(source.get(start as usize..end as usize).is_some());
                Self { start, end }
            }

            #[inline]
            pub const fn len(self) -> u32 {
                debug_assert!(self.end >= self.start);
                self.end - self.start
            }

            #[inline]
            pub const fn is_empty(self) -> bool {
                self.start == self.end
            }

            #[doc(hidden)]
            #[inline]
            pub const fn raw(self) -> u64 {
                self.start as u64 | ((self.end as u64) << 32)
            }

            /// # Safety
            ///
            /// The caller must ensure the encoded range identifies a string of
            /// this handle's encoding in the AST where it will be used.
            #[doc(hidden)]
            #[inline]
            pub const unsafe fn from_raw_unchecked(raw: u64) -> Self {
                Self {
                    start: raw as u32,
                    end: (raw >> 32) as u32,
                }
            }
        }
    };
}

define_ast_string!(AstUtf8);
define_ast_string!(AstWtf8);

impl AstUtf8 {
    #[inline]
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self {
            start: raw as u32,
            end: (raw >> 32) as u32,
        }
    }
}

impl From<AstUtf8> for AstWtf8 {
    #[inline]
    fn from(value: AstUtf8) -> Self {
        Self {
            start: value.start,
            end: value.end,
        }
    }
}
