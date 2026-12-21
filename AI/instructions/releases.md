# Releases

`dev` is the default branch and integration target. Open feature and fix PRs into `dev`. Promote a tested candidate to `main` through a reviewed PR. Review the exact release commit, then authorized maintainers can tag that commit with the manifest's version, such as `v0.1.0`. Keep existing tags and historical release assets intact.

## Maintainer controls

Linkek is the sole member of `@BatchRouter/wiz-maintainers`. The protected `dev` and `main` branches require a pull request, independent CI checks and code-owner review for community changes. The team has a PR-only exception to the review rule for its own changes. Required CI also applies to the team's PRs. Force pushes and branch deletion are blocked.

Only the maintainer team can create version tags matching `v*`. These tags are protected from updates and deletion. Organization owners retain GitHub's authority to change repository policy.

## CoreWiz

Bump the workspace version in `Cargo.toml` and update `Cargo.lock` before promotion. Preserve the license and crate notice in each source package. Run `cargo package --locked --workspace` and check both packages against the intended source revision.

The CoreWiz CI workflow runs on PRs and pushes to `dev` or `main`. A version-tag push runs the native matrix again. Publication requires all checks, a tag version matching the Cargo manifest, and a commit on `main`. The workflow uploads the verified `wiz-ui-<version>.crate`, `wiz-mounts-<version>.crate`, `CoreWiz-Setup.ewz` offline viewer and `SHA256SUMS` to the GitHub release. The library is distributed through Git and GitHub Releases.

Check the published release anonymously and verify both crate checksums and the viewer digest against `SHA256SUMS`. Record the released Git commit. Applications should pin that reviewed commit and commit their updated lockfiles.

## Apps

Follow each app's packaging and upgrade instructions. Test supported native and portable installs, preserve user configuration, and verify each downloaded asset and advertised checksum. Update StartWiz links using the published artifact names and confirm the links as an anonymous visitor.
