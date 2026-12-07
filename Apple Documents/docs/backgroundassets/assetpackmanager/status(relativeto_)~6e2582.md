---
title: "status(relativeTo:)"
path: /documentation/backgroundassets/assetpackmanager/status(relativeto:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/status(relativeto:)
kind: method
module: Background Assets
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+"
---

# status(relativeTo:)

*Instance Method*

Checks the current status relative to a particular asset pack.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+

```swift
func status(relativeTo assetPack: AssetPack) async throws -> AssetPack.Status
```

## Parameters

- `assetPack`: The asset pack.

## Return Value

The current status relative to the asset pack.

## Discussion

This method checks whether any version of the specified asset pack is currently downloaded. If one is, then it determines the version relationship between the downloaded asset pack and the specified asset pack. If they have different version numbers, then the returned status value will contain [`outOfDate`](../assetpack/status/outofdate.md). The returned status value will contain [`updateAvailable`](../assetpack/status/updateavailable.md) only if the relevant asset pack on the server hasn’t been further updated since the initialization of the provided [`AssetPack`](../assetpack.md) instance.

For example, consider the following sequence of events, assuming that version 1 of the relevant asset pack is already available locally:

1. Your app calls [`assetPack(withID:)`](../assetpackmanifest/assetpack(withid_)~323d77.md) on the [`AssetPackManifest`](../assetpackmanifest.md) instance that [`manifest`](manifest.md) returns to obtain an [`AssetPack`](../assetpack.md) instance.
2. The asset pack is updated to version 2 on the server.
3. Your app calls this method, passing the [`AssetPack`](../assetpack.md) instance from step 1.

In this case, the returned status value will indicate that the downloaded asset pack is up to date. Generally, you shouldn’t need to handle this type of situation explicitly because the system automatically polls for updates periodically in the background.

This method doesn’t automatically trigger any downloads, updates, or removals.

## See Also

### Managing asset packs

- [`checkForUpdates()`](checkforupdates().md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailability(of:requireLatestVersion:)`](ensurelocalavailability(of_requirelatestversion_)~02fb4c.md) — Ensures that an asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailability(of:requireLatestVersions:)`](ensurelocalavailability(of_requirelatestversions_)~bec390.md) — Ensures the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocally(withID:)`](assetpackisavailablelocally(withid_)~a39340.md) — Checks whether an asset pack is available locally.
- [`localStatus(ofAssetPackWithID:)`](localstatus(ofassetpackwithid_)~b8049c.md) — Checks an asset pack’s local status.
- [`AssetPack.Status`](../assetpack/status.md) — The status of an asset pack.
- [`remove(assetPackWithID:)`](remove(assetpackwithid_)~9f4449.md) — Removes the specified asset pack from the device.
- [`status(ofAssetPackWithID:)`](status(ofassetpackwithid_)~ae57e6.md) — Checks an asset pack’s status. *(deprecated)*
- [`ensureLocalAvailability(of:)`](ensurelocalavailability(of_)~d91744.md) — Ensures that the specified asset pack is available locally, performing a download if necessary. *(deprecated)*
