use std::alloc::{Layout, dealloc};
use std::cmp::Ordering;
use std::ptr::{self, NonNull};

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
        Self {
            weight,
            height,
            symbol,
        }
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
        Self {
            value,
            left: None,
            right: None,
        }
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

impl<T> Drop for PNode<T> {
    fn drop(&mut self) {
        let mut pending = Vec::new();

        if let Some(left) = self.left.take() {
            pending.push(left);
        }
        if let Some(right) = self.right.take() {
            pending.push(right);
        }

        while let Some(node) = pending.pop() {
            let raw = node.as_ptr();

            unsafe {
                if let Some(left) = (*raw).left.take() {
                    pending.push(left);
                }
                if let Some(right) = (*raw).right.take() {
                    pending.push(right);
                }

                ptr::drop_in_place(ptr::addr_of_mut!((*raw).value));
                dealloc(raw.cast(), Layout::new::<PNode<T>>());
            }
        }
    }
}
