use crate::{
    c_api::{CallScopable, CallScope},
    ffi::tCarPenaltyHead,
};

pub trait TqListItem {
    type Head: TqListHead<Item = Self>;

    fn next_ptr(&self) -> *mut Self;
    fn prev_ptr(&self) -> *mut *mut Self;
}

pub trait TqListHead {
    type Item: TqListItem<Head = Self>;
    fn first_ptr(&self) -> *mut Self::Item;
    fn last_ptr(&self) -> *mut *mut Self::Item;
}

pub struct TqList<'call, H: TqListHead>(CallScope<'call, H>);
impl<'call, H: TqListHead> TqList<'call, H> {
    fn first(&self) -> Option<&<H as TqListHead>::Item> {
        unsafe { self.0.first_ptr().as_ref() }
    }
    fn last(&self) -> Option<&<H as TqListHead>::Item> {
        unsafe { self.0.last_ptr().as_ref().and_then(|l| l.as_ref()) }
    }
    pub(crate) fn iter_from_ref(this: &H) -> TqIter<<H as TqListHead>::Item> {
        TqIter(<H as TqListHead>::first_ptr(unsafe { &*this }))
    }
}

pub(crate) struct TqIter<I: TqListItem>(*mut I);

impl<I: TqListItem> Iterator for TqIter<I> {
    type Item = *mut I;
    fn next(&mut self) -> Option<Self::Item> {
        if self.0.is_null() {
            None
        } else {
            let next = unsafe { &*self.0 }.next_ptr();
            Some(std::mem::replace(&mut self.0, next))
        }
    }
}

macro_rules! tailq_list {
    {$head:ty, $item:ty, link = $link:ident} =>
    {
        impl TqListItem for $item {
            type Head = $head;
            fn next_ptr(&self) -> *mut Self {
                self.$link.tqe_next
            }
            fn prev_ptr(&self) -> *mut *mut Self {
                self.$link.tqe_prev
            }
        }

        impl TqListHead for $head {
            type Item = $item;
            fn first_ptr(&self) -> *mut Self::Item {
                self.tqh_first
            }
            fn last_ptr(&self) -> *mut *mut Self::Item {
                self.tqh_last
            }
        }
    }
}

tailq_list!(
    crate::ffi::tCarPenaltyHead,
    crate::ffi::tCarPenalty,
    link = link
);
