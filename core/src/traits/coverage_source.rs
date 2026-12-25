// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::traits::coverage_failure::CoverageFailure;
use crate::traits::export::Export;
use crate::traits::package_context::PackageContext;

pub trait CoverageSource {
    fn export(&self, packages: &[PackageContext]) -> Result<Export, CoverageFailure>;
}
