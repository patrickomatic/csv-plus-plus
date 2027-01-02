- [ ] Update the root version in `Cargo.toml` and refresh `Cargo.lock`. Check the `csvp` version and dependency before publishing both crates.
- [ ] Install the cargo-dist version pinned in `dist-workspace.toml`. Run `make check-release` to validate the workflow, build the native binary and preview the archives for the new tag.
- [ ] If the workflow is stale, run `dist generate --mode ci`, review the diff and repeat the check.
- [ ] Commit the changes, push to main and wait for CI to pass.
- [ ] Run `make publish` from the repository root. It checks the release plan, runs `make builddev`, publishes csvp and csvpp to crates.io, then creates a signed version tag. If the parser is unchanged and its version is already on crates.io, use `make publish SKIP_CSVP=1`. To sign in a separate terminal, add `MANUAL_TAG=1` and run the printed tag command at the release commit.
- [ ] Run `git push origin --tags`. The Release workflow builds the archives and installers and publishes them to GitHub.
- [ ] Verify the GitHub release includes both installers, all five platform archives and their checksums.

If a tag build fails, check the failed job before retrying. A rerun uses the workflow from the original commit. Preserve the signed tag and avoid republishing crates that already succeeded.
