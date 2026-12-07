---
title: "allAssetPacks"
path: /documentation/backgroundassets/assetpackmanager/allassetpacks
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/allassetpacks
kind: property
module: Background Assets
platforms: "iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)"
---

# allAssetPacks

*Instance Property*

The asset packs that are available to download.

**Availability:** iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)

```swift
var allAssetPacks: Set<AssetPack> { get async throws }
```

## Discussion

Accessing this property may cause an attempt to get the latest asset-pack information from the server.

## See Also

### Accessing asset packs

- [`manifest`](manifest.md) — The manifest of asset packs that are available to download.
- [`AssetPackManifest`](../assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`assetPack(withID:)`](assetpack(withid_)~323d77.md) — Returns the asset pack with the given ID. *(deprecated)*
