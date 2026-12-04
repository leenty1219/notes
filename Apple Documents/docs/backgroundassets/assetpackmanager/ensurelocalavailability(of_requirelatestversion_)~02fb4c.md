---
title: "ensureLocalAvailability(of:requireLatestVersion:)"
path: /documentation/backgroundassets/assetpackmanager/ensurelocalavailability(of:requirelatestversion:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/ensurelocalavailability(of:requirelatestversion:)
kind: method
module: Background Assets
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+"
---

# ensureLocalAvailability(of:requireLatestVersion:)

*Instance Method*

Ensures that an asset pack is available locally, performing a download if necessary.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+

```swift
func ensureLocalAvailability(of assetPack: AssetPack, requireLatestVersion shouldUpdate: Bool = false) async throws
```

## Parameters

- `assetPack`: The asset pack the local availability of which to ensure.
- `shouldUpdate`: Whether to require that the latest version be available locally. When `true` is passed to this parameter, the method will wait for the update (if there indeed is one available) to be downloaded before returning. When `false` is passed, the method won’t check for updates and won’t attempt to download any.

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Discussion

This method checks whether the asset pack is currently downloaded. If it isn’t, then the system schedules it to be downloaded and waits for the download to finish. If the method returns without throwing, the framework guarantees that the requested asset pack is now available locally. If the method throws, then the asset pack *isn’t* guaranteed to be available locally. You can optionally monitor download progress by awaiting status updates from [`statusUpdates`](statusupdates.md) or [`statusUpdates(forAssetPackWithID:)`](statusupdates(forassetpackwithid_)~c0866c.md) in a separate task.

To download multiple asset packs at the same time, use [`ensureLocalAvailability(of:requireLatestVersions:)`](ensurelocalavailability(of_requirelatestversions_)~bec390.md).

> **Throws**
>
> When the system can’t ensure the asset pack’s local availability.

## See Also

### Managing asset packs

- [`checkForUpdates()`](checkforupdates().md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailability(of:requireLatestVersions:)`](ensurelocalavailability(of_requirelatestversions_)~bec390.md) — Ensures the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocally(withID:)`](assetpackisavailablelocally(withid_)~a39340.md) — Checks whether an asset pack is available locally.
- [`status(relativeTo:)`](status(relativeto_)~6e2582.md) — Checks the current status relative to a particular asset pack.
- [`localStatus(ofAssetPackWithID:)`](localstatus(ofassetpackwithid_)~b8049c.md) — Checks an asset pack’s local status.
- [`AssetPack.Status`](../assetpack/status.md) — The status of an asset pack.
- [`remove(assetPackWithID:)`](remove(assetpackwithid_)~9f4449.md) — Removes the specified asset pack from the device.
- [`status(ofAssetPackWithID:)`](status(ofassetpackwithid_)~ae57e6.md) — Checks an asset pack’s status. *(deprecated)*
- [`ensureLocalAvailability(of:)`](ensurelocalavailability(of_)~d91744.md) — Ensures that the specified asset pack is available locally, performing a download if necessary. *(deprecated)*
