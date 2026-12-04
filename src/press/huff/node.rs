use std::cmp::Ordering;
use std::ptr::NonNull;

pub type PNodePtr<T> = NonNull<PNode<T>>;
pub type Link<T> = Option<PNodePtr<T>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key {
    pub weight: u64,
    pub height: u32,
    pub symbol: u8,
}

impl Key {
    #[inline]
    pub fn new(weight: u64, height: u32, symbol: u8) -> Self {
        Self { weight, height, symbol: symbol as u8 }
    }
}

impl Ord for Key {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.weight
            .cmp(&other.weight)
            .then_with(|| self.height.cmp(&other.height))
            .then_with(|| self.symbol.cmp(&other.symbol))
    }
}

impl PartialOrd for Key {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct PNode<T> {
    pub value: T,
    pub left: Link<T>,
    pub right: Link<T>,
}

impl<T> PNode<T> {
    #[inline]
    pub fn new(value: T) -> Self
    where
        T: Into<u32> + Copy,
    {
        Self { value, left: None, right: None }
    }

    #[inline]
    pub fn ptr(self) -> PNodePtr<T> {
        Box::leak(Box::new(self)).into()
    }

    #[inline]
    pub fn is_leaf(&self) -> bool {
        self.left.is_none() && self.right.is_none()
    }
}

// Ordering lives on Key now, not on PNode — PNode is payload + links.
// (Your Drop impl stays exactly as it was.)
impl<T> Drop for PNode<T> {
    fn drop(&mut self) {
        if let Some(l) = self.left.take() {
            unsafe { drop(Box::from_raw(l.as_ptr())) };
        }
        if let Some(r) = self.right.take() {
            unsafe { drop(Box::from_raw(r.as_ptr())) };
        }
    }
}
