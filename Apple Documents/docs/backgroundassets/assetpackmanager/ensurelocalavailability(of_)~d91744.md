---
title: "ensureLocalAvailability(of:)"
path: /documentation/backgroundassets/assetpackmanager/ensurelocalavailability(of:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/ensurelocalavailability(of:)
kind: method
module: Background Assets
platforms: "iOS 26.0+ (deprecated 26.4), iPadOS 26.0+ (deprecated 26.4), Mac Catalyst 26.0+ (deprecated 26.4), macOS 26.0+ (deprecated 26.4), tvOS 26.0+ (deprecated 26.4), visionOS 26.0+ (deprecated 26.4)"
---

# ensureLocalAvailability(of:)

*Instance Method*

Ensures that the specified asset pack is available locally, performing a download if necessary.

**Availability:** iOS 26.0+ (deprecated 26.4), iPadOS 26.0+ (deprecated 26.4), Mac Catalyst 26.0+ (deprecated 26.4), macOS 26.0+ (deprecated 26.4), tvOS 26.0+ (deprecated 26.4), visionOS 26.0+ (deprecated 26.4)

```swift
func ensureLocalAvailability(of assetPack: AssetPack) async throws
```

## Parameters

- `assetPack`: The asset pack the local availability of which to ensure.

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)

## Discussion

This method checks whether the asset pack is currently downloaded. If it isn’t, then the system schedules it to be downloaded and waits for the download to complete. It’s guaranteed that the requested asset pack will be available locally once this method returns without throwing. If the method throws, then the asset pack *isn’t* guaranteed to be available locally. You can optionally monitor download progress by awaiting status updates from [`statusUpdates`](statusupdates.md) or [`statusUpdates(forAssetPackWithID:)`](statusupdates(forassetpackwithid_)~c0866c.md) in a separate task.

> **Throws**
>
> When the asset pack can’t be downloaded.

## See Also

### Managing asset packs

- [`checkForUpdates()`](checkforupdates().md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailability(of:requireLatestVersion:)`](ensurelocalavailability(of_requirelatestversion_)~02fb4c.md) — Ensures that an asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailability(of:requireLatestVersions:)`](ensurelocalavailability(of_requirelatestversions_)~bec390.md) — Ensures the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocally(withID:)`](assetpackisavailablelocally(withid_)~a39340.md) — Checks whether an asset pack is available locally.
- [`status(relativeTo:)`](status(relativeto_)~6e2582.md) — Checks the current status relative to a particular asset pack.
- [`localStatus(ofAssetPackWithID:)`](localstatus(ofassetpackwithid_)~b8049c.md) — Checks an asset pack’s local status.
- [`AssetPack.Status`](../assetpack/status.md) — The status of an asset pack.
- [`remove(assetPackWithID:)`](remove(assetpackwithid_)~9f4449.md) — Removes the specified asset pack from the device.
- [`status(ofAssetPackWithID:)`](status(ofassetpackwithid_)~ae57e6.md) — Checks an asset pack’s status. *(deprecated)*
