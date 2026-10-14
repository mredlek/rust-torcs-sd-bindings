use derive_more::From;
use nalgebra::Point3;
use uom::si::{f32::Acceleration, Units};

use crate::prelude::*;

#[derive(Copy, Clone, From)]
#[from(&'this crate::ffi::t3Dd)]
struct Ct3Dd<'this>(&'this crate::ffi::t3Dd);

#[derive(Copy, Clone, From)]
struct Ct3Df<'this>(&'this crate::ffi::t3Df);

#[derive(Copy, Clone, From)]
struct Ct3Di<'this>(&'this crate::ffi::t3Di);

#[derive(Copy, Clone, From)]
struct CPosd<'this>(&'this crate::ffi::tPosd);

#[derive(Copy, Clone, From)]
struct CDynPt<'this>(&'this crate::ffi::tDynPt);

#[derive(getset::CopyGetters)]
pub struct EulerAngle {
    #[getset(get_copy = "pub")]
    roll: Angle,
    #[getset(get_copy = "pub")]
    pitch: Angle,
    #[getset(get_copy = "pub")]
    yaw: Angle,
}

pub trait Posd {
    fn xyz(&self) -> (f32, f32, f32);
    fn euler_angle(&self) -> (f32, f32, f32);
    fn rotation(&self) -> Rotation3;
}

pub trait DynPt {
    fn point(&self) -> Point3<Length>;
    fn euler_angle(&self) -> EulerAngle;
    fn rotation(&self) -> Rotation3 {
        self.euler_angle().into()
    }
    fn velocity(&self) -> Vector3<Velocity>;
    fn velocity_euler_angle(&self) -> EulerAngle;
    fn velocity_rotation(&self) -> Rotation3 {
        self.velocity_euler_angle().into()
    }
    fn acceleration(&self) -> Vector3<Acceleration>;
    fn acceleration_euler_angle(&self) -> EulerAngle;
    fn acceleration_rotation(&self) -> Rotation3 {
        self.acceleration_euler_angle().into()
    }
}

pub trait Pt3D<T>
where
    T: std::fmt::Debug + nalgebra::Scalar,
{
    fn point(&self) -> Point3<T>;
}

impl<'this> Posd for CPosd<'this> {
    fn xyz(&self) -> (f32, f32, f32) {
        (self.0.x, self.0.y, self.0.z)
    }
    fn euler_angle(&self) -> (f32, f32, f32) {
        (self.0.ax, self.0.ay, self.0.az)
    }
    fn rotation(&self) -> Rotation3 {
        Rotation3::from_euler_angles(self.0.ax, self.0.ay, self.0.az)
    }
}

impl Posd for crate::ffi::tPosd {
    fn xyz(&self) -> (f32, f32, f32) {
        (self.x, self.y, self.z)
    }

    fn euler_angle(&self) -> (f32, f32, f32) {
        (self.ax, self.ay, self.az)
    }

    fn rotation(&self) -> Rotation3 {
        Rotation3::from_euler_angles(self.ax, self.ay, self.az)
    }
}

impl DynPt for crate::ffi::tDynPt {
    fn point(&self) -> Point3<Length> {
        let (x, y, z) = self.pos.xyz();
        Point3::<Length>::new(
            Length::new::<meter>(x),
            Length::new::<meter>(y),
            Length::new::<meter>(z),
        )
    }
    fn euler_angle(&self) -> EulerAngle {
        self.pos.euler_angle().into()
    }
    fn velocity(&self) -> Vector3<Velocity> {
        let (x, y, z) = self.vel.xyz();
        Vector3::<Velocity>::new(
            Velocity::new::<meter_per_second>(x),
            Velocity::new::<meter_per_second>(y),
            Velocity::new::<meter_per_second>(z),
        )
    }
    fn velocity_euler_angle(&self) -> EulerAngle {
        self.vel.into()
    }
    fn acceleration(&self) -> Vector3<Acceleration> {
        let (x, y, z) = self.acc.xyz();
        Vector3::<_>::new(
            Acceleration::new::<meter_per_second_squared>(x),
            Acceleration::new::<meter_per_second_squared>(y),
            Acceleration::new::<meter_per_second_squared>(z),
        )
    }
    fn acceleration_euler_angle(&self) -> EulerAngle {
        self.acc.into()
    }
}

impl<'this> DynPt for CDynPt<'this> {
    fn point(&self) -> Point3<Length> {
        self.0.point()
    }
    fn euler_angle(&self) -> EulerAngle {
        self.0.euler_angle()
    }
    fn velocity(&self) -> Vector3<Velocity> {
        self.0.velocity()
    }
    fn velocity_euler_angle(&self) -> EulerAngle {
        self.0.velocity_euler_angle()
    }
    fn acceleration(&self) -> Vector3<Acceleration> {
        self.0.acceleration()
    }
    fn acceleration_euler_angle(&self) -> EulerAngle {
        self.0.acceleration_euler_angle()
    }
}

impl From<(f32, f32, f32)> for EulerAngle {
    fn from((roll, pitch, yaw): (f32, f32, f32)) -> Self {
        EulerAngle {
            roll: Angle::new::<radian>(roll),
            pitch: Angle::new::<radian>(pitch),
            yaw: Angle::new::<radian>(yaw),
        }
    }
}
impl From<crate::ffi::tPosd> for EulerAngle {
    fn from(value: crate::ffi::tPosd) -> Self {
        EulerAngle {
            roll: Angle::new::<radian>(value.ax),
            pitch: Angle::new::<radian>(value.ay),
            yaw: Angle::new::<radian>(value.az),
        }
    }
}
impl<'this> From<CPosd<'this>> for EulerAngle {
    fn from(value: CPosd) -> Self {
        let value = value.0;
        EulerAngle {
            roll: Angle::new::<radian>(value.ax),
            pitch: Angle::new::<radian>(value.ay),
            yaw: Angle::new::<radian>(value.az),
        }
    }
}
impl Into<Rotation3> for EulerAngle {
    fn into(self) -> Rotation3 {
        Rotation3::from_euler_angles(self.roll.value, self.pitch.value, self.yaw.value)
    }
}

impl Pt3D<Length> for crate::ffi::t3Df {
    fn point(&self) -> Point3<Length> {
        Point3::new(
            Length::new::<meter>(self.x),
            Length::new::<meter>(self.y),
            Length::new::<meter>(self.z),
        )
    }
}
impl Pt3D<Length> for crate::ffi::t3Dd {
    fn point(&self) -> Point3<Length> {
        Point3::new(
            Length::new::<meter>(self.x),
            Length::new::<meter>(self.y),
            Length::new::<meter>(self.z),
        )
    }
}

/*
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
*/
