---
title: "status(ofAssetPackWithID:)"
path: /documentation/backgroundassets/assetpackmanager/status(ofassetpackwithid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/status(ofassetpackwithid:)
kind: method
module: Background Assets
platforms: "iOS 26.0+ (deprecated 26.4), iPadOS 26.0+ (deprecated 26.4), Mac Catalyst 26.0+ (deprecated 26.4), macOS 26.0+ (deprecated 26.4), tvOS 26.0+ (deprecated 26.4), visionOS 26.0+ (deprecated 26.4)"
---

# status(ofAssetPackWithID:)

*Instance Method*

Checks an asset pack’s status.

**Availability:** iOS 26.0+ (deprecated 26.4), iPadOS 26.0+ (deprecated 26.4), Mac Catalyst 26.0+ (deprecated 26.4), macOS 26.0+ (deprecated 26.4), tvOS 26.0+ (deprecated 26.4), visionOS 26.0+ (deprecated 26.4)

```swift
func status(ofAssetPackWithID assetPackID: String) async throws -> AssetPack.Status
```

## Parameters

- `assetPackID`: The asset pack’s ID.

## Return Value

The asset pack’s status.

## Discussion

This method attempts to get the latest asset-pack information from the server. It doesn’t automatically trigger any downloads, updates, or removals.

> **Throws**
>
> [`ManagedBackgroundAssetsError.assetPackNotFound(withID:)`](../managedbackgroundassetserror/assetpacknotfound(withid_)~97b37c.md) when no asset pack with the given ID is found.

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
- [`ensureLocalAvailability(of:)`](ensurelocalavailability(of_)~d91744.md) — Ensures that the specified asset pack is available locally, performing a download if necessary. *(deprecated)*
