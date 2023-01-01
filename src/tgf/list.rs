pub trait TgfList {
    type Entry: AsRef<TgfLink<Self::Entry>> + AsMut<TgfLink<Self::Entry>>;
    fn to_head(&self) -> &TgfHead<Self::Entry>;
    fn to_head_mut(&mut self) -> &mut TgfHead<Self::Entry>;
}

macro_rules! tailq_list {
    { entry: $entry:ty, link: $link:ident }
    => {
        impl AsRef<TgfLink<Self>> for $entry
        {
            fn as_ref(&self) -> &TgfLink<Self>
            {
                unsafe { std::mem::transmute::<&_, &TgfLink<Self>>(&self.$link) }
            }
        }
        impl AsMut<TgfLink<Self>> for $entry
        {
            fn as_mut(&mut self) -> &mut TgfLink<Self>
            {
                unsafe { std::mem::transmute::<&mut _, &mut TgfLink<Self>>(&mut self.$link) }
            }
        }
    };
    { head: $head:ty, entry: $entry:ty, link: $link:ident }
    => {
        impl AsRef<TgfHead<$entry>> for $head
        {
            fn as_ref(&self) -> &TgfHead<$entry>
            {
                unsafe { std::mem::transmute::<&_, &TgfHead<$entry>>(&self) }
            }
        }
        impl AsMut<TgfHead<$entry>> for $head
        {
            fn as_mut(&mut self) -> &mut TgfHead<$entry>
            {
                unsafe { std::mem::transmute::<&mut _, &mut TgfHead<$entry>>(self) }
            }
        }

        tailq_list! { entry: crate::ffi::CarPenalty, link: link }

        impl TgfList for $head
        {
            type Entry = $entry;

            fn to_head(&self) -> &TgfHead<Self::Entry>
            {
                <Self as AsRef<TgfHead<$entry>>>::as_ref(self)
            }
            fn to_head_mut(&mut self) -> &mut TgfHead<Self::Entry>
            {
                <Self as AsMut<TgfHead<$entry>>>::as_mut(self)
            }
        }
    }
}

tailq_list! { head: crate::ffi::CarPenaltyHead, entry: crate::ffi::CarPenalty, link: link }

impl<T> TgfList for TgfHead<T>
where
    T: AsRef<TgfLink<T>> + AsMut<TgfLink<T>>,
{
    type Entry = T;

    fn to_head(&self) -> &TgfHead<Self::Entry> {
        self
    }

    fn to_head_mut(&mut self) -> &mut TgfHead<Self::Entry> {
        self
    }
}

/*
impl TgfList for crate::ffi::CarPenaltyHead
{
    type Entry = crate::ffi::CarPenalty;

    fn into_head(self) -> TgfHead<Self::Entry>
    {
        unsafe { std::mem::transmute::<TgfHead<Self::Entry>>(self) }
    }
    fn link(entry: Self::Entry) -> TgfLink<Self::Entry>
    {
        unsafe { std::mem::transmute::<TgfLink<Self::Entry>>(entry.link) }
    }
}*/

#[repr(C)]
pub struct TgfHead<T>(TgfEntry<T>);

#[repr(C)]
pub struct TgfLink<T>(TgfEntry<T>);

#[repr(C)]
pub struct TgfEntry<T> {
    tqe_next: *mut T, // For the head, this correspondends with the first item
    tqe_prev: *mut TgfEntry<T>, // For the head, this points to the last entry
}

pub struct CList<T>(T)
where
    T: TgfList;

impl<T: TgfList> CList<T> {
    fn link(entry: &<T as TgfList>::Entry) -> &TgfLink<<T as TgfList>::Entry> {
        entry.as_ref()
    }

    fn link_mut(entry: &mut <T as TgfList>::Entry) -> &mut TgfLink<<T as TgfList>::Entry> {
        entry.as_mut()
    }

    fn next_ptr(entry: &<T as TgfList>::Entry) -> *mut <T as TgfList>::Entry {
        entry.as_ref().tqe_next
    }
    fn next_mut_ptr(entry: &mut <T as TgfList>::Entry) -> &mut *mut <T as TgfList>::Entry {
        &mut entry.as_mut().tqe_next
    }
    fn prev_ptr(entry: &<T as TgfList>::Entry) -> *mut *mut <T as TgfList>::Entry {
        entry.as_ref().tqe_prev
    }
    fn prev_mut_ptr(entry: &mut <T as TgfList>::Entry) -> &mut *mut <T as TgfList>::Entry {
        unsafe { &mut *entry.as_ref().tqe_prev }
    }

    pub fn init(&mut self) {
        let mut head = self.0.to_head_mut();
        head.tqh_first = std::ptr::null_mut();
        head.tqh_last = &mut head.tqh_first;
    }

    pub fn first(&self) -> Option<&<T as TgfList>::Entry> {
        let head = self.0.to_head();
        if head.tqh_first == std::ptr::null_mut() {
            None
        } else {
            Some(unsafe { &*head.tqh_first })
        }
    }
    pub fn last(&self) -> Option<&<T as TgfList>::Entry> {
        let head = self.0.to_head();
        let last = unsafe { (*(*head.tqh_last as *mut TgfHead<<T as TgfList>::Entry>)).tqh_last };
        if last == std::ptr::null_mut() {
            None
        } else {
            Some(unsafe { &**last })
        }
    }
    pub fn insert_first(&mut self, mut value: <T as TgfList>::Entry) {
        let next = self.0.to_head_mut().tqh_first;
        *Self::next_mut_ptr(&mut value) = next;
        if next != std::ptr::null_mut() {
            unsafe {
                *&mut Self::prev_ptr(&mut *self.0.to_head_mut().tqh_first) =
                    Self::next_mut_ptr(&mut value);
            }
        } else {
            self.0.to_head_mut().tqh_last = Self::next_mut_ptr(&mut value);
        }
        self.0.to_head_mut().tqh_first = &mut value;
        value.as_mut().tqe_prev = &mut self.0.to_head_mut().tqh_first;
    }
    pub fn insert_last(&mut self, mut value: <T as TgfList>::Entry) {
        *Self::next_mut_ptr(&mut value) = std::ptr::null_mut();
        *&mut Self::prev_ptr(&value) = self.0.to_head_mut().tqh_last;
        unsafe {
            *self.0.to_head_mut().tqh_last = &mut value;
            self.0.to_head_mut().tqh_last = Self::next_mut_ptr(&mut value);
        }
    }
}

enum CListIter<'iter, T>
where
    T: TgfList,
{
    Start(&'iter T),
    Current(&'iter T, &'iter <T as TgfList>::Entry),
    End(&'iter T),
}

impl<'iter, T: TgfList> Iterator for CListIter<'iter, T> {
    type Item = &'iter <T as TgfList>::Entry;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Start(head) => {
                let first: &'iter *mut <T as TgfList>::Entry =
                    &<T as TgfList>::to_head(head).tqh_first;
                if *first == std::ptr::null_mut() {
                    None
                } else {
                    *self = Self::Current(head, unsafe { &**first });
                    Some(unsafe { &**first })
                }
            }
            Self::Current(head, current) => {
                let next = CList::<T>::next_ptr(current);
                if next == std::ptr::null_mut() {
                    *self = Self::End(head);
                    None
                } else {
                    *self = Self::Current(head, unsafe { &*next });
                    Some(unsafe { &*next })
                }
            }
            Self::End(_) => None,
        }
    }
}

impl<'iter, T: TgfList> std::iter::DoubleEndedIterator for CListIter<'iter, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        match self {
            Self::Start(_) => None,
            CListIter::Start(head) => None,
            CListIter::Current(head, current) => {
                let res = unsafe { *(current.as_ref().tqe_prev as *mut TqfHead<<T as TgfList>::Entry)).tqh_last };
                if res == std::ptr::null_mut() {
                    *self = CListItem::Start(head);
                    None
                } else {
                    let res = unsafe { &*res };
                    *self = CListIter::Current(head, &*res)
                    res
                }
            },
            CListIter::End(head) => {
                let res = 
            }
        }
    }
}

impl TgfEntry<T>
{
    fn next_ptr(&self) -> *mut T
    {
        self.tqe_next
    }

    fn next_ptr_option(&self) -> Option<*mut T>
    {
        if self.tqe_next == std::ptr::null() {
            None
        }
        else {
            Some(self.tqe_next)
        }
    }

    fn prev_entry_ptr(&self) -> *mut TgyEntry<T>
    {
        self.tqe_prev
    }

    fn prev_entry_ptr_option(&self) -> Option<*mut TgyEntry<T>>
    {
        if self.tqe_prev == std::ptr::null() {
            None
        }
        else {
            Some(self.tqe_prev)
        }
    }

    fn read_next(&self) -> Option<&T>
    {
        self.next_ptr_option().map(|ptr: *mut T| unsafe { &*ptr })
    }

    fn read_prev(&self) -> Option<&TgfEnty<T>>
    {
        self.prev_ptr_option().map(|ptr: *mut T| unsafe { &*ptr })
    }
}

impl<T> TgfHead<T>
{
    fn first(&self) -> Option<&T>
    {
        if self.0.tqe_next == std::ptr::null() {
            None,
        } else {

        }
    }
}

impl<T> TgfLink<T>
{
    fn current(&self) -> &T
    {
        let current_ptr = self.prev_entry_ptr().next_ptr();
        unsafe { &*current_ptr }
    }
}

