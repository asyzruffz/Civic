use super::{Selection, StorageAccess};
use crate::panels::View;
use std::ops::Deref;

pub(crate) struct BagView<'a> {
    base: &'a View<'a>,
    pub(super) bag: &'a Selection,
    pub(super) storage: &'a StorageAccess,
}

impl<'a> BagView<'a> {
    pub fn new(base: &'a View<'a>, bag: &'a Selection, storage: &'a StorageAccess) -> Self {
        Self { base, bag, storage }
    }
}

impl<'a> Deref for BagView<'a> {
    type Target = View<'a>;

    fn deref(&self) -> &Self::Target {
        self.base
    }
}
