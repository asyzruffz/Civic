use super::Browse;
use crate::panels::View;
use std::ops::Deref;

pub(crate) struct CareerView<'a> {
    base: &'a View<'a>,
    pub(super) browse: &'a Browse,
}

impl<'a> CareerView<'a> {
    pub(crate) fn new(base: &'a View<'a>, browse: &'a Browse) -> Self {
        Self { base, browse }
    }
}

impl<'a> Deref for CareerView<'a> {
    type Target = View<'a>;

    fn deref(&self) -> &Self::Target {
        self.base
    }
}
