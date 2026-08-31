const _: () = ::protobuf::__internal::assert_compatible_gencode_version("4.33.4-release");
// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut common__empty_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct empty {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<empty>
}

impl ::protobuf::Message for empty {}

impl ::std::default::Default for empty {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for empty {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `empty` is `Sync` because it does not implement interior mutability.
//    Neither does `emptyMut`.
unsafe impl Sync for empty {}

// SAFETY:
// - `empty` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for empty {}

impl ::protobuf::Proxied for empty {
  type View<'msg> = emptyView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for empty {}

impl ::protobuf::MutProxied for empty {
  type Mut<'msg> = emptyMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct emptyView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, empty>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for emptyView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for emptyView<'msg> {
  type Message = empty;
}

impl ::std::fmt::Debug for emptyView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for emptyView<'_> {
  fn default() -> emptyView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, empty>> for emptyView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, empty>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> emptyView<'msg> {

  pub fn to_owned(&self) -> empty {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

}

// SAFETY:
// - `emptyView` is `Sync` because it does not support mutation.
unsafe impl Sync for emptyView<'_> {}

// SAFETY:
// - `emptyView` is `Send` because while its alive a `emptyMut` cannot.
// - `emptyView` does not use thread-local data.
unsafe impl Send for emptyView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for emptyView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for emptyView<'msg> {}

impl<'msg> ::protobuf::AsView for emptyView<'msg> {
  type Proxied = empty;
  fn as_view(&self) -> ::protobuf::View<'msg, empty> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for emptyView<'msg> {
  fn into_view<'shorter>(self) -> emptyView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<empty> for emptyView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> empty {
    let mut dst = empty::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<empty> for emptyMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> empty {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for empty {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for emptyView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for emptyMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct emptyMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, empty>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for emptyMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for emptyMut<'msg> {
  type Message = empty;
}

impl ::std::fmt::Debug for emptyMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, empty>> for emptyMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, empty>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> emptyMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, empty> {
    self.inner
  }

  pub fn to_owned(&self) -> empty {
    ::protobuf::AsView::as_view(self).to_owned()
  }

}

// SAFETY:
// - `emptyMut` does not perform any shared mutation.
unsafe impl Send for emptyMut<'_> {}

// SAFETY:
// - `emptyMut` does not perform any shared mutation.
unsafe impl Sync for emptyMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for emptyMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for emptyMut<'msg> {}

impl<'msg> ::protobuf::AsView for emptyMut<'msg> {
  type Proxied = empty;
  fn as_view(&self) -> ::protobuf::View<'_, empty> {
    emptyView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for emptyMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, empty>
  where
      'msg: 'shorter {
    emptyView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for emptyMut<'msg> {
  type MutProxied = empty;
  fn as_mut(&mut self) -> emptyMut<'msg> {
    emptyMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for emptyMut<'msg> {
  fn into_mut<'shorter>(self) -> emptyMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl empty {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, empty> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> emptyView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> emptyMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

}  // impl empty

impl ::std::ops::Drop for empty {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for empty {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for empty {
  type Proxied = Self;
  fn as_view(&self) -> emptyView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for empty {
  type MutProxied = Self;
  fn as_mut(&mut self) -> emptyMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for empty {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::common__empty_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$");
        ::protobuf::__internal::runtime::link_mini_table(
            super::common__empty_msg_init.0, &[], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::common__empty_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for empty {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for empty {
  type Msg = empty;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<empty> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for empty {
  type Msg = empty;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<empty> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for emptyMut<'_> {
  type Msg = empty;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<empty> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for emptyMut<'_> {
  type Msg = empty;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<empty> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for emptyView<'_> {
  type Msg = empty;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<empty> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for emptyMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut common__header_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct header {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<header>
}

impl ::protobuf::Message for header {}

impl ::std::default::Default for header {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for header {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `header` is `Sync` because it does not implement interior mutability.
//    Neither does `headerMut`.
unsafe impl Sync for header {}

// SAFETY:
// - `header` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for header {}

impl ::protobuf::Proxied for header {
  type View<'msg> = headerView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for header {}

impl ::protobuf::MutProxied for header {
  type Mut<'msg> = headerMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct headerView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, header>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for headerView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for headerView<'msg> {
  type Message = header;
}

impl ::std::fmt::Debug for headerView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for headerView<'_> {
  fn default() -> headerView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, header>> for headerView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, header>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> headerView<'msg> {

  pub fn to_owned(&self) -> header {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // MSGID: optional uint64
  pub fn MSGID(self) -> u64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u64_at_index(
        0, (0u64).into()
      ).try_into().unwrap()
    }
  }

  // ServiceID: optional int32
  pub fn ServiceID(self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        1, (0i32).into()
      ).try_into().unwrap()
    }
  }

  // ServiceGoalID: optional int32
  pub fn ServiceGoalID(self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        2, (0i32).into()
      ).try_into().unwrap()
    }
  }

  // token: optional string
  pub fn token(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        3, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }

}

// SAFETY:
// - `headerView` is `Sync` because it does not support mutation.
unsafe impl Sync for headerView<'_> {}

// SAFETY:
// - `headerView` is `Send` because while its alive a `headerMut` cannot.
// - `headerView` does not use thread-local data.
unsafe impl Send for headerView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for headerView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for headerView<'msg> {}

impl<'msg> ::protobuf::AsView for headerView<'msg> {
  type Proxied = header;
  fn as_view(&self) -> ::protobuf::View<'msg, header> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for headerView<'msg> {
  fn into_view<'shorter>(self) -> headerView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<header> for headerView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> header {
    let mut dst = header::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<header> for headerMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> header {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for header {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for headerView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for headerMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct headerMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, header>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for headerMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for headerMut<'msg> {
  type Message = header;
}

impl ::std::fmt::Debug for headerMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, header>> for headerMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, header>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> headerMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, header> {
    self.inner
  }

  pub fn to_owned(&self) -> header {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // MSGID: optional uint64
  pub fn MSGID(&self) -> u64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u64_at_index(
        0, (0u64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_MSGID(&mut self, val: u64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_u64_at_index(
        0, val.into()
      )
    }
  }

  // ServiceID: optional int32
  pub fn ServiceID(&self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        1, (0i32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_ServiceID(&mut self, val: i32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        1, val.into()
      )
    }
  }

  // ServiceGoalID: optional int32
  pub fn ServiceGoalID(&self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        2, (0i32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_ServiceGoalID(&mut self, val: i32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        2, val.into()
      )
    }
  }

  // token: optional string
  pub fn token(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        3, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_token(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    let s = val.into_proxied(::protobuf::__internal::Private);
    let (view, arena) =
      s.into_inner(::protobuf::__internal::Private).into_raw_parts();

    let parent_arena = self.inner.arena();
    parent_arena.fuse(&arena);

    unsafe {
      self.inner.ptr_mut().set_base_field_string_at_index(
        3,
        view,
      );
    }
  }

}

// SAFETY:
// - `headerMut` does not perform any shared mutation.
unsafe impl Send for headerMut<'_> {}

// SAFETY:
// - `headerMut` does not perform any shared mutation.
unsafe impl Sync for headerMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for headerMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for headerMut<'msg> {}

impl<'msg> ::protobuf::AsView for headerMut<'msg> {
  type Proxied = header;
  fn as_view(&self) -> ::protobuf::View<'_, header> {
    headerView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for headerMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, header>
  where
      'msg: 'shorter {
    headerView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for headerMut<'msg> {
  type MutProxied = header;
  fn as_mut(&mut self) -> headerMut<'msg> {
    headerMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for headerMut<'msg> {
  fn into_mut<'shorter>(self) -> headerMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl header {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, header> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> headerView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> headerMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // MSGID: optional uint64
  pub fn MSGID(&self) -> u64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u64_at_index(
        0, (0u64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_MSGID(&mut self, val: u64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_u64_at_index(
        0, val.into()
      )
    }
  }

  // ServiceID: optional int32
  pub fn ServiceID(&self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        1, (0i32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_ServiceID(&mut self, val: i32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        1, val.into()
      )
    }
  }

  // ServiceGoalID: optional int32
  pub fn ServiceGoalID(&self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        2, (0i32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_ServiceGoalID(&mut self, val: i32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        2, val.into()
      )
    }
  }

  // token: optional string
  pub fn token(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        3, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_token(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    let s = val.into_proxied(::protobuf::__internal::Private);
    let (view, arena) =
      s.into_inner(::protobuf::__internal::Private).into_raw_parts();

    let parent_arena = self.inner.arena();
    parent_arena.fuse(&arena);

    unsafe {
      self.inner.ptr_mut().set_base_field_string_at_index(
        3,
        view,
      );
    }
  }

}  // impl header

impl ::std::ops::Drop for header {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for header {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for header {
  type Proxied = Self;
  fn as_view(&self) -> headerView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for header {
  type MutProxied = Self;
  fn as_mut(&mut self) -> headerMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for header {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::common__header_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$,P(P(P1X");
        ::protobuf::__internal::runtime::link_mini_table(
            super::common__header_msg_init.0, &[], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::common__header_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for header {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for header {
  type Msg = header;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<header> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for header {
  type Msg = header;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<header> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for headerMut<'_> {
  type Msg = header;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<header> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for headerMut<'_> {
  type Msg = header;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<header> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for headerView<'_> {
  type Msg = header;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<header> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for headerMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut common__error_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct error {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<error>
}

impl ::protobuf::Message for error {}

impl ::std::default::Default for error {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for error {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `error` is `Sync` because it does not implement interior mutability.
//    Neither does `errorMut`.
unsafe impl Sync for error {}

// SAFETY:
// - `error` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for error {}

impl ::protobuf::Proxied for error {
  type View<'msg> = errorView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for error {}

impl ::protobuf::MutProxied for error {
  type Mut<'msg> = errorMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct errorView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, error>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for errorView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for errorView<'msg> {
  type Message = error;
}

impl ::std::fmt::Debug for errorView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for errorView<'_> {
  fn default() -> errorView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, error>> for errorView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, error>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> errorView<'msg> {

  pub fn to_owned(&self) -> error {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // head: optional message common.header
  pub fn has_head(self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn head_opt(self) -> ::protobuf::Optional<super::headerView<'msg>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(self) -> super::headerView<'msg> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::headerView::default())
  }

  // msg: optional string
  pub fn msg(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }

}

// SAFETY:
// - `errorView` is `Sync` because it does not support mutation.
unsafe impl Sync for errorView<'_> {}

// SAFETY:
// - `errorView` is `Send` because while its alive a `errorMut` cannot.
// - `errorView` does not use thread-local data.
unsafe impl Send for errorView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for errorView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for errorView<'msg> {}

impl<'msg> ::protobuf::AsView for errorView<'msg> {
  type Proxied = error;
  fn as_view(&self) -> ::protobuf::View<'msg, error> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for errorView<'msg> {
  fn into_view<'shorter>(self) -> errorView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<error> for errorView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> error {
    let mut dst = error::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<error> for errorMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> error {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for error {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for errorView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for errorMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct errorMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, error>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for errorMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for errorMut<'msg> {
  type Message = error;
}

impl ::std::fmt::Debug for errorMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, error>> for errorMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, error>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> errorMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, error> {
    self.inner
  }

  pub fn to_owned(&self) -> error {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // head: optional message common.header
  pub fn has_head(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn clear_head(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        0
      );
    }
  }
  pub fn head_opt(&self) -> ::protobuf::Optional<super::headerView<'_>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(&self) -> super::headerView<'_> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::headerView::default())
  }
  pub fn head_mut(&mut self) -> super::headerMut<'_> {
     let ptr = unsafe {
       self.inner.ptr_mut().get_or_create_mutable_message_at_index(
         0, self.inner.arena()
       ).unwrap()
     };
     ::protobuf::__internal::runtime::MessageMutInner::from_parent(
         self.as_message_mut_inner(::protobuf::__internal::Private),
         ptr
     ).into()
  }
  pub fn set_head(&mut self,
    val: impl ::protobuf::IntoProxied<super::header>) {

    unsafe {
      ::protobuf::__internal::runtime::message_set_sub_message(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val
      );
    }
  }

  // msg: optional string
  pub fn msg(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_msg(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    let s = val.into_proxied(::protobuf::__internal::Private);
    let (view, arena) =
      s.into_inner(::protobuf::__internal::Private).into_raw_parts();

    let parent_arena = self.inner.arena();
    parent_arena.fuse(&arena);

    unsafe {
      self.inner.ptr_mut().set_base_field_string_at_index(
        1,
        view,
      );
    }
  }

}

// SAFETY:
// - `errorMut` does not perform any shared mutation.
unsafe impl Send for errorMut<'_> {}

// SAFETY:
// - `errorMut` does not perform any shared mutation.
unsafe impl Sync for errorMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for errorMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for errorMut<'msg> {}

impl<'msg> ::protobuf::AsView for errorMut<'msg> {
  type Proxied = error;
  fn as_view(&self) -> ::protobuf::View<'_, error> {
    errorView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for errorMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, error>
  where
      'msg: 'shorter {
    errorView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for errorMut<'msg> {
  type MutProxied = error;
  fn as_mut(&mut self) -> errorMut<'msg> {
    errorMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for errorMut<'msg> {
  fn into_mut<'shorter>(self) -> errorMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl error {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, error> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> errorView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> errorMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // head: optional message common.header
  pub fn has_head(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn clear_head(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        0
      );
    }
  }
  pub fn head_opt(&self) -> ::protobuf::Optional<super::headerView<'_>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(&self) -> super::headerView<'_> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::headerView::default())
  }
  pub fn head_mut(&mut self) -> super::headerMut<'_> {
     let ptr = unsafe {
       self.inner.ptr_mut().get_or_create_mutable_message_at_index(
         0, self.inner.arena()
       ).unwrap()
     };
     ::protobuf::__internal::runtime::MessageMutInner::from_parent(
         self.as_message_mut_inner(::protobuf::__internal::Private),
         ptr
     ).into()
  }
  pub fn set_head(&mut self,
    val: impl ::protobuf::IntoProxied<super::header>) {

    unsafe {
      ::protobuf::__internal::runtime::message_set_sub_message(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val
      );
    }
  }

  // msg: optional string
  pub fn msg(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_msg(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    let s = val.into_proxied(::protobuf::__internal::Private);
    let (view, arena) =
      s.into_inner(::protobuf::__internal::Private).into_raw_parts();

    let parent_arena = self.inner.arena();
    parent_arena.fuse(&arena);

    unsafe {
      self.inner.ptr_mut().set_base_field_string_at_index(
        1,
        view,
      );
    }
  }

}  // impl error

impl ::std::ops::Drop for error {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for error {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for error {
  type Proxied = Self;
  fn as_view(&self) -> errorView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for error {
  type MutProxied = Self;
  fn as_mut(&mut self) -> errorMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for error {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::common__error_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$31X");
        ::protobuf::__internal::runtime::link_mini_table(
            super::common__error_msg_init.0, &[<super::header as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            ], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::common__error_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for error {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for error {
  type Msg = error;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<error> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for error {
  type Msg = error;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<error> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for errorMut<'_> {
  type Msg = error;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<error> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for errorMut<'_> {
  type Msg = error;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<error> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for errorView<'_> {
  type Msg = error;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<error> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for errorMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut common__logs_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct logs {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<logs>
}

impl ::protobuf::Message for logs {}

impl ::std::default::Default for logs {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for logs {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `logs` is `Sync` because it does not implement interior mutability.
//    Neither does `logsMut`.
unsafe impl Sync for logs {}

// SAFETY:
// - `logs` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for logs {}

impl ::protobuf::Proxied for logs {
  type View<'msg> = logsView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for logs {}

impl ::protobuf::MutProxied for logs {
  type Mut<'msg> = logsMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct logsView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, logs>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for logsView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for logsView<'msg> {
  type Message = logs;
}

impl ::std::fmt::Debug for logsView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for logsView<'_> {
  fn default() -> logsView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, logs>> for logsView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, logs>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> logsView<'msg> {

  pub fn to_owned(&self) -> logs {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // head: optional message common.header
  pub fn has_head(self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn head_opt(self) -> ::protobuf::Optional<super::headerView<'msg>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(self) -> super::headerView<'msg> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::headerView::default())
  }

  // msg: optional string
  pub fn msg(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }

}

// SAFETY:
// - `logsView` is `Sync` because it does not support mutation.
unsafe impl Sync for logsView<'_> {}

// SAFETY:
// - `logsView` is `Send` because while its alive a `logsMut` cannot.
// - `logsView` does not use thread-local data.
unsafe impl Send for logsView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for logsView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for logsView<'msg> {}

impl<'msg> ::protobuf::AsView for logsView<'msg> {
  type Proxied = logs;
  fn as_view(&self) -> ::protobuf::View<'msg, logs> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for logsView<'msg> {
  fn into_view<'shorter>(self) -> logsView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<logs> for logsView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> logs {
    let mut dst = logs::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<logs> for logsMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> logs {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for logs {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for logsView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for logsMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct logsMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, logs>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for logsMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for logsMut<'msg> {
  type Message = logs;
}

impl ::std::fmt::Debug for logsMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, logs>> for logsMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, logs>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> logsMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, logs> {
    self.inner
  }

  pub fn to_owned(&self) -> logs {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // head: optional message common.header
  pub fn has_head(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn clear_head(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        0
      );
    }
  }
  pub fn head_opt(&self) -> ::protobuf::Optional<super::headerView<'_>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(&self) -> super::headerView<'_> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::headerView::default())
  }
  pub fn head_mut(&mut self) -> super::headerMut<'_> {
     let ptr = unsafe {
       self.inner.ptr_mut().get_or_create_mutable_message_at_index(
         0, self.inner.arena()
       ).unwrap()
     };
     ::protobuf::__internal::runtime::MessageMutInner::from_parent(
         self.as_message_mut_inner(::protobuf::__internal::Private),
         ptr
     ).into()
  }
  pub fn set_head(&mut self,
    val: impl ::protobuf::IntoProxied<super::header>) {

    unsafe {
      ::protobuf::__internal::runtime::message_set_sub_message(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val
      );
    }
  }

  // msg: optional string
  pub fn msg(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_msg(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    let s = val.into_proxied(::protobuf::__internal::Private);
    let (view, arena) =
      s.into_inner(::protobuf::__internal::Private).into_raw_parts();

    let parent_arena = self.inner.arena();
    parent_arena.fuse(&arena);

    unsafe {
      self.inner.ptr_mut().set_base_field_string_at_index(
        1,
        view,
      );
    }
  }

}

// SAFETY:
// - `logsMut` does not perform any shared mutation.
unsafe impl Send for logsMut<'_> {}

// SAFETY:
// - `logsMut` does not perform any shared mutation.
unsafe impl Sync for logsMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for logsMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for logsMut<'msg> {}

impl<'msg> ::protobuf::AsView for logsMut<'msg> {
  type Proxied = logs;
  fn as_view(&self) -> ::protobuf::View<'_, logs> {
    logsView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for logsMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, logs>
  where
      'msg: 'shorter {
    logsView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for logsMut<'msg> {
  type MutProxied = logs;
  fn as_mut(&mut self) -> logsMut<'msg> {
    logsMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for logsMut<'msg> {
  fn into_mut<'shorter>(self) -> logsMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl logs {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, logs> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> logsView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> logsMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // head: optional message common.header
  pub fn has_head(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn clear_head(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        0
      );
    }
  }
  pub fn head_opt(&self) -> ::protobuf::Optional<super::headerView<'_>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(&self) -> super::headerView<'_> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::headerView::default())
  }
  pub fn head_mut(&mut self) -> super::headerMut<'_> {
     let ptr = unsafe {
       self.inner.ptr_mut().get_or_create_mutable_message_at_index(
         0, self.inner.arena()
       ).unwrap()
     };
     ::protobuf::__internal::runtime::MessageMutInner::from_parent(
         self.as_message_mut_inner(::protobuf::__internal::Private),
         ptr
     ).into()
  }
  pub fn set_head(&mut self,
    val: impl ::protobuf::IntoProxied<super::header>) {

    unsafe {
      ::protobuf::__internal::runtime::message_set_sub_message(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val
      );
    }
  }

  // msg: optional string
  pub fn msg(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_msg(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    let s = val.into_proxied(::protobuf::__internal::Private);
    let (view, arena) =
      s.into_inner(::protobuf::__internal::Private).into_raw_parts();

    let parent_arena = self.inner.arena();
    parent_arena.fuse(&arena);

    unsafe {
      self.inner.ptr_mut().set_base_field_string_at_index(
        1,
        view,
      );
    }
  }

}  // impl logs

impl ::std::ops::Drop for logs {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for logs {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for logs {
  type Proxied = Self;
  fn as_view(&self) -> logsView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for logs {
  type MutProxied = Self;
  fn as_mut(&mut self) -> logsMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for logs {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::common__logs_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$31X");
        ::protobuf::__internal::runtime::link_mini_table(
            super::common__logs_msg_init.0, &[<super::header as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            ], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::common__logs_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for logs {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for logs {
  type Msg = logs;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<logs> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for logs {
  type Msg = logs;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<logs> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for logsMut<'_> {
  type Msg = logs;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<logs> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for logsMut<'_> {
  type Msg = logs;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<logs> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for logsView<'_> {
  type Msg = logs;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<logs> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for logsMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



