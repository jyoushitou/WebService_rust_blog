const _: () = ::protobuf::__internal::assert_compatible_gencode_version("4.33.4-release");
// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut Blog__get_0articles_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct get_articles {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<get_articles>
}

impl ::protobuf::Message for get_articles {}

impl ::std::default::Default for get_articles {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for get_articles {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `get_articles` is `Sync` because it does not implement interior mutability.
//    Neither does `get_articlesMut`.
unsafe impl Sync for get_articles {}

// SAFETY:
// - `get_articles` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for get_articles {}

impl ::protobuf::Proxied for get_articles {
  type View<'msg> = get_articlesView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for get_articles {}

impl ::protobuf::MutProxied for get_articles {
  type Mut<'msg> = get_articlesMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct get_articlesView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, get_articles>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for get_articlesView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for get_articlesView<'msg> {
  type Message = get_articles;
}

impl ::std::fmt::Debug for get_articlesView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for get_articlesView<'_> {
  fn default() -> get_articlesView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, get_articles>> for get_articlesView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, get_articles>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> get_articlesView<'msg> {

  pub fn to_owned(&self) -> get_articles {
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

  // slug: optional string
  pub fn slug(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }

  // count: optional int32
  pub fn count(self) -> i32 {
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

  // articles: optional string
  pub fn articles(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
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
// - `get_articlesView` is `Sync` because it does not support mutation.
unsafe impl Sync for get_articlesView<'_> {}

// SAFETY:
// - `get_articlesView` is `Send` because while its alive a `get_articlesMut` cannot.
// - `get_articlesView` does not use thread-local data.
unsafe impl Send for get_articlesView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for get_articlesView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for get_articlesView<'msg> {}

impl<'msg> ::protobuf::AsView for get_articlesView<'msg> {
  type Proxied = get_articles;
  fn as_view(&self) -> ::protobuf::View<'msg, get_articles> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for get_articlesView<'msg> {
  fn into_view<'shorter>(self) -> get_articlesView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<get_articles> for get_articlesView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> get_articles {
    let mut dst = get_articles::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<get_articles> for get_articlesMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> get_articles {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for get_articles {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for get_articlesView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for get_articlesMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct get_articlesMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, get_articles>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for get_articlesMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for get_articlesMut<'msg> {
  type Message = get_articles;
}

impl ::std::fmt::Debug for get_articlesMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, get_articles>> for get_articlesMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, get_articles>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> get_articlesMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, get_articles> {
    self.inner
  }

  pub fn to_owned(&self) -> get_articles {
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

  // slug: optional string
  pub fn slug(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_slug(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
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

  // count: optional int32
  pub fn count(&self) -> i32 {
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
  pub fn set_count(&mut self, val: i32) {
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

  // articles: optional string
  pub fn articles(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        3, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_articles(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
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
// - `get_articlesMut` does not perform any shared mutation.
unsafe impl Send for get_articlesMut<'_> {}

// SAFETY:
// - `get_articlesMut` does not perform any shared mutation.
unsafe impl Sync for get_articlesMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for get_articlesMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for get_articlesMut<'msg> {}

impl<'msg> ::protobuf::AsView for get_articlesMut<'msg> {
  type Proxied = get_articles;
  fn as_view(&self) -> ::protobuf::View<'_, get_articles> {
    get_articlesView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for get_articlesMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, get_articles>
  where
      'msg: 'shorter {
    get_articlesView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for get_articlesMut<'msg> {
  type MutProxied = get_articles;
  fn as_mut(&mut self) -> get_articlesMut<'msg> {
    get_articlesMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for get_articlesMut<'msg> {
  fn into_mut<'shorter>(self) -> get_articlesMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl get_articles {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, get_articles> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> get_articlesView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> get_articlesMut<'_> {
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

  // slug: optional string
  pub fn slug(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_slug(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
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

  // count: optional int32
  pub fn count(&self) -> i32 {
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
  pub fn set_count(&mut self, val: i32) {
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

  // articles: optional string
  pub fn articles(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        3, (b"").into()
      )
    };
    // SAFETY: The runtime doesn't require ProtoStr to be UTF-8.
    unsafe { ::protobuf::ProtoStr::from_utf8_unchecked(str_view.as_ref()) }
  }
  pub fn set_articles(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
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

}  // impl get_articles

impl ::std::ops::Drop for get_articles {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for get_articles {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for get_articles {
  type Proxied = Self;
  fn as_view(&self) -> get_articlesView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for get_articles {
  type MutProxied = Self;
  fn as_mut(&mut self) -> get_articlesMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for get_articles {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::Blog__get_0articles_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$31X(P1X");
        ::protobuf::__internal::runtime::link_mini_table(
            super::Blog__get_0articles_msg_init.0, &[<super::header as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            ], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::Blog__get_0articles_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for get_articles {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for get_articles {
  type Msg = get_articles;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<get_articles> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for get_articles {
  type Msg = get_articles;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<get_articles> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for get_articlesMut<'_> {
  type Msg = get_articles;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<get_articles> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for get_articlesMut<'_> {
  type Msg = get_articles;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<get_articles> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for get_articlesView<'_> {
  type Msg = get_articles;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<get_articles> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for get_articlesMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut Blog__article_0head_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct article_head {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<article_head>
}

impl ::protobuf::Message for article_head {}

impl ::std::default::Default for article_head {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for article_head {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `article_head` is `Sync` because it does not implement interior mutability.
//    Neither does `article_headMut`.
unsafe impl Sync for article_head {}

// SAFETY:
// - `article_head` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for article_head {}

impl ::protobuf::Proxied for article_head {
  type View<'msg> = article_headView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for article_head {}

impl ::protobuf::MutProxied for article_head {
  type Mut<'msg> = article_headMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct article_headView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, article_head>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for article_headView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for article_headView<'msg> {
  type Message = article_head;
}

impl ::std::fmt::Debug for article_headView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for article_headView<'_> {
  fn default() -> article_headView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, article_head>> for article_headView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, article_head>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> article_headView<'msg> {

  pub fn to_owned(&self) -> article_head {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

}

// SAFETY:
// - `article_headView` is `Sync` because it does not support mutation.
unsafe impl Sync for article_headView<'_> {}

// SAFETY:
// - `article_headView` is `Send` because while its alive a `article_headMut` cannot.
// - `article_headView` does not use thread-local data.
unsafe impl Send for article_headView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for article_headView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for article_headView<'msg> {}

impl<'msg> ::protobuf::AsView for article_headView<'msg> {
  type Proxied = article_head;
  fn as_view(&self) -> ::protobuf::View<'msg, article_head> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for article_headView<'msg> {
  fn into_view<'shorter>(self) -> article_headView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<article_head> for article_headView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> article_head {
    let mut dst = article_head::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<article_head> for article_headMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> article_head {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for article_head {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for article_headView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for article_headMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct article_headMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, article_head>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for article_headMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for article_headMut<'msg> {
  type Message = article_head;
}

impl ::std::fmt::Debug for article_headMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, article_head>> for article_headMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, article_head>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> article_headMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, article_head> {
    self.inner
  }

  pub fn to_owned(&self) -> article_head {
    ::protobuf::AsView::as_view(self).to_owned()
  }

}

// SAFETY:
// - `article_headMut` does not perform any shared mutation.
unsafe impl Send for article_headMut<'_> {}

// SAFETY:
// - `article_headMut` does not perform any shared mutation.
unsafe impl Sync for article_headMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for article_headMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for article_headMut<'msg> {}

impl<'msg> ::protobuf::AsView for article_headMut<'msg> {
  type Proxied = article_head;
  fn as_view(&self) -> ::protobuf::View<'_, article_head> {
    article_headView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for article_headMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, article_head>
  where
      'msg: 'shorter {
    article_headView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for article_headMut<'msg> {
  type MutProxied = article_head;
  fn as_mut(&mut self) -> article_headMut<'msg> {
    article_headMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for article_headMut<'msg> {
  fn into_mut<'shorter>(self) -> article_headMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl article_head {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, article_head> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> article_headView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> article_headMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

}  // impl article_head

impl ::std::ops::Drop for article_head {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for article_head {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for article_head {
  type Proxied = Self;
  fn as_view(&self) -> article_headView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for article_head {
  type MutProxied = Self;
  fn as_mut(&mut self) -> article_headMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for article_head {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::Blog__article_0head_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$");
        ::protobuf::__internal::runtime::link_mini_table(
            super::Blog__article_0head_msg_init.0, &[], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::Blog__article_0head_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for article_head {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for article_head {
  type Msg = article_head;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_head> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for article_head {
  type Msg = article_head;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_head> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for article_headMut<'_> {
  type Msg = article_head;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_head> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for article_headMut<'_> {
  type Msg = article_head;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_head> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for article_headView<'_> {
  type Msg = article_head;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_head> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for article_headMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut Blog__article_0content_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct article_content {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<article_content>
}

impl ::protobuf::Message for article_content {}

impl ::std::default::Default for article_content {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for article_content {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `article_content` is `Sync` because it does not implement interior mutability.
//    Neither does `article_contentMut`.
unsafe impl Sync for article_content {}

// SAFETY:
// - `article_content` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl Send for article_content {}

impl ::protobuf::Proxied for article_content {
  type View<'msg> = article_contentView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for article_content {}

impl ::protobuf::MutProxied for article_content {
  type Mut<'msg> = article_contentMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct article_contentView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, article_content>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for article_contentView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for article_contentView<'msg> {
  type Message = article_content;
}

impl ::std::fmt::Debug for article_contentView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for article_contentView<'_> {
  fn default() -> article_contentView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, article_content>> for article_contentView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, article_content>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> article_contentView<'msg> {

  pub fn to_owned(&self) -> article_content {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // head: optional message Blog.article_head
  pub fn has_head(self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(0)
    }
  }
  pub fn head_opt(self) -> ::protobuf::Optional<super::article_headView<'msg>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(self) -> super::article_headView<'msg> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::article_headView::default())
  }

}

// SAFETY:
// - `article_contentView` is `Sync` because it does not support mutation.
unsafe impl Sync for article_contentView<'_> {}

// SAFETY:
// - `article_contentView` is `Send` because while its alive a `article_contentMut` cannot.
// - `article_contentView` does not use thread-local data.
unsafe impl Send for article_contentView<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for article_contentView<'msg> {}
impl<'msg> ::protobuf::ViewProxy<'msg> for article_contentView<'msg> {}

impl<'msg> ::protobuf::AsView for article_contentView<'msg> {
  type Proxied = article_content;
  fn as_view(&self) -> ::protobuf::View<'msg, article_content> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for article_contentView<'msg> {
  fn into_view<'shorter>(self) -> article_contentView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<article_content> for article_contentView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> article_content {
    let mut dst = article_content::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<article_content> for article_contentMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> article_content {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::runtime::EntityType for article_content {
    type Tag = ::protobuf::__internal::runtime::MessageTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for article_contentView<'msg> {
    type Tag = ::protobuf::__internal::runtime::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::runtime::EntityType for article_contentMut<'msg> {
    type Tag = ::protobuf::__internal::runtime::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct article_contentMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, article_content>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for article_contentMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for article_contentMut<'msg> {
  type Message = article_content;
}

impl ::std::fmt::Debug for article_contentMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, article_content>> for article_contentMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, article_content>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> article_contentMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, article_content> {
    self.inner
  }

  pub fn to_owned(&self) -> article_content {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // head: optional message Blog.article_head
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
  pub fn head_opt(&self) -> ::protobuf::Optional<super::article_headView<'_>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(&self) -> super::article_headView<'_> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::article_headView::default())
  }
  pub fn head_mut(&mut self) -> super::article_headMut<'_> {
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
    val: impl ::protobuf::IntoProxied<super::article_head>) {

    unsafe {
      ::protobuf::__internal::runtime::message_set_sub_message(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val
      );
    }
  }

}

// SAFETY:
// - `article_contentMut` does not perform any shared mutation.
unsafe impl Send for article_contentMut<'_> {}

// SAFETY:
// - `article_contentMut` does not perform any shared mutation.
unsafe impl Sync for article_contentMut<'_> {}

impl<'msg> ::protobuf::Proxy<'msg> for article_contentMut<'msg> {}
impl<'msg> ::protobuf::MutProxy<'msg> for article_contentMut<'msg> {}

impl<'msg> ::protobuf::AsView for article_contentMut<'msg> {
  type Proxied = article_content;
  fn as_view(&self) -> ::protobuf::View<'_, article_content> {
    article_contentView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for article_contentMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, article_content>
  where
      'msg: 'shorter {
    article_contentView {
      inner: ::protobuf::__internal::runtime::MessageViewInner::view_of_mut(self.inner.clone())
    }
  }
}

impl<'msg> ::protobuf::AsMut for article_contentMut<'msg> {
  type MutProxied = article_content;
  fn as_mut(&mut self) -> article_contentMut<'msg> {
    article_contentMut { inner: self.inner }
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for article_contentMut<'msg> {
  fn into_mut<'shorter>(self) -> article_contentMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl article_content {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, article_content> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> article_contentView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> article_contentMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // head: optional message Blog.article_head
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
  pub fn head_opt(&self) -> ::protobuf::Optional<super::article_headView<'_>> {
        ::protobuf::Optional::new(self.head(), self.has_head())
  }
  pub fn head(&self) -> super::article_headView<'_> {
    let submsg = unsafe {
      self.inner.ptr().get_message_at_index(0)
    };
    submsg
        .map(|ptr| unsafe { ::protobuf::__internal::runtime::MessageViewInner::wrap(ptr).into() })
       .unwrap_or(super::article_headView::default())
  }
  pub fn head_mut(&mut self) -> super::article_headMut<'_> {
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
    val: impl ::protobuf::IntoProxied<super::article_head>) {

    unsafe {
      ::protobuf::__internal::runtime::message_set_sub_message(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val
      );
    }
  }

}  // impl article_content

impl ::std::ops::Drop for article_content {
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for article_content {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for article_content {
  type Proxied = Self;
  fn as_view(&self) -> article_contentView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for article_content {
  type MutProxied = Self;
  fn as_mut(&mut self) -> article_contentMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for article_content {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::Blog__article_0content_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$3");
        ::protobuf::__internal::runtime::link_mini_table(
            super::Blog__article_0content_msg_init.0, &[<super::article_head as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            ], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::Blog__article_0content_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for article_content {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for article_content {
  type Msg = article_content;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_content> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for article_content {
  type Msg = article_content;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_content> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for article_contentMut<'_> {
  type Msg = article_content;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_content> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for article_contentMut<'_> {
  type Msg = article_content;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_content> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for article_contentView<'_> {
  type Msg = article_content;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<article_content> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for article_contentMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



