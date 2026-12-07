---
title: "checkForUpdates()"
path: /documentation/backgroundassets/assetpackmanager/checkforupdates()
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/checkforupdates()
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# checkForUpdates()

*Instance Method*

Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
@discardableResult func checkForUpdates() async throws -> (updatingIDs: Set<String>, removedIDs: Set<String>)
```

## Return Value

A 2-tuple with the set of IDs of asset packs that are being updated and the set of IDs of asset packs that were removed as a result of the check for updates. Neither updates nor removals that weren’t triggered by the check for updates are taken into account.

## Discussion

This method waits for any downloads that it schedules to be registered with the download manager, but it doesn’t wait for those downloads to begin or to finish. If you want to monitor download progress, then you should await status updates on [`statusUpdates`](statusupdates.md) or [`statusUpdates(forAssetPackWithID:)`](statusupdates(forassetpackwithid_)~c0866c.md).

## See Also

### Managing asset packs

- [`ensureLocalAvailability(of:requireLatestVersion:)`](ensurelocalavailability(of_requirelatestversion_)~02fb4c.md) — Ensures that an asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailability(of:requireLatestVersions:)`](ensurelocalavailability(of_requirelatestversions_)~bec390.md) — Ensures the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocally(withID:)`](assetpackisavailablelocally(withid_)~a39340.md) — Checks whether an asset pack is available locally.
- [`status(relativeTo:)`](status(relativeto_)~6e2582.md) — Checks the current status relative to a particular asset pack.
- [`localStatus(ofAssetPackWithID:)`](localstatus(ofassetpackwithid_)~b8049c.md) — Checks an asset pack’s local status.
- [`AssetPack.Status`](../assetpack/status.md) — The status of an asset pack.
- [`remove(assetPackWithID:)`](remove(assetpackwithid_)~9f4449.md) — Removes the specified asset pack from the device.
- [`status(ofAssetPackWithID:)`](status(ofassetpackwithid_)~ae57e6.md) — Checks an asset pack’s status. *(deprecated)*
- [`ensureLocalAvailability(of:)`](ensurelocalavailability(of_)~d91744.md) — Ensures that the specified asset pack is available locally, performing a download if necessary. *(deprecated)*
