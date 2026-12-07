---
title: "assetPack(withID:)"
path: /documentation/backgroundassets/assetpackmanager/assetpack(withid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/assetpack(withid:)
kind: method
module: Background Assets
platforms: "iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)"
---

# assetPack(withID:)

*Instance Method*

Returns the asset pack with the given ID.

**Availability:** iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)

```swift
func assetPack(withID id: String) async throws -> AssetPack
```

## Parameters

- `id`: The asset pack’s ID.

## Return Value

The asset pack.

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)

## Discussion

This method may attempt to get the latest asset-pack information from the server if the system hasn’t cached that information locally. To force the system to get the latest information from the server unconditionally, call [`checkForUpdates()`](checkforupdates().md).

> **Throws**
>
> [`ManagedBackgroundAssetsError.assetPackNotFound(withID:)`](../managedbackgroundassetserror/assetpacknotfound(withid_)~97b37c.md) when no asset pack with the given ID is found.

## See Also

### Accessing asset packs

- [`manifest`](manifest.md) — The manifest of asset packs that are available to download.
- [`AssetPackManifest`](../assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`allAssetPacks`](allassetpacks.md) — The asset packs that are available to download. *(deprecated)*
