---
title: "localStatus(ofAssetPackWithID:)"
path: /documentation/backgroundassets/assetpackmanager/localstatus(ofassetpackwithid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/localstatus(ofassetpackwithid:)
kind: method
module: Background Assets
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+"
---

# localStatus(ofAssetPackWithID:)

*Instance Method*

Checks an asset pack’s local status.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+

```swift
func localStatus(ofAssetPackWithID assetPackID: String) async -> AssetPack.Status
```

## Parameters

- `assetPackID`: The asset pack’s ID.

## Return Value

The asset pack’s local status.

## Discussion

This method checks only status values that are determinable offline. It doesn’t induce any network traffic or automatically trigger any downloads, updates, or removals. The following status values are determinable offline:

- [`outOfDate`](../assetpack/status/outofdate.md) (in some situations)
- [`obsolete`](../assetpack/status/obsolete.md) (in some situations)
- [`downloaded`](../assetpack/status/downloaded.md)

Because this method doesn’t communicate with the server, it can’t determine whether a particular asset pack exists in the first place. Instead, it returns an empty status value when provided a nonexistent asset-pack ID, which is indistinguishable from the situation in which the asset pack does indeed exist but hasn’t yet been downloaded. Use [`status(ofAssetPackWithID:)`](status(ofassetpackwithid_)~ae57e6.md) to get a full view of an asset pack’s status.

## See Also

### Managing asset packs

- [`checkForUpdates()`](checkforupdates().md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailability(of:requireLatestVersion:)`](ensurelocalavailability(of_requirelatestversion_)~02fb4c.md) — Ensures that an asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailability(of:requireLatestVersions:)`](ensurelocalavailability(of_requirelatestversions_)~bec390.md) — Ensures the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocally(withID:)`](assetpackisavailablelocally(withid_)~a39340.md) — Checks whether an asset pack is available locally.
- [`status(relativeTo:)`](status(relativeto_)~6e2582.md) — Checks the current status relative to a particular asset pack.
- [`AssetPack.Status`](../assetpack/status.md) — The status of an asset pack.
- [`remove(assetPackWithID:)`](remove(assetpackwithid_)~9f4449.md) — Removes the specified asset pack from the device.
- [`status(ofAssetPackWithID:)`](status(ofassetpackwithid_)~ae57e6.md) — Checks an asset pack’s status. *(deprecated)*
- [`ensureLocalAvailability(of:)`](ensurelocalavailability(of_)~d91744.md) — Ensures that the specified asset pack is available locally, performing a download if necessary. *(deprecated)*
