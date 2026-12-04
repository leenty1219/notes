---
title: "manifest"
path: /documentation/backgroundassets/assetpackmanager/manifest
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/manifest
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# manifest

*Instance Property*

The manifest of asset packs that are available to download.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var manifest: AssetPackManifest { get async throws }
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## See Also

### Accessing asset packs

- [`AssetPackManifest`](../assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`allAssetPacks`](allassetpacks.md) — The asset packs that are available to download. *(deprecated)*
- [`assetPack(withID:)`](assetpack(withid_)~323d77.md) — Returns the asset pack with the given ID. *(deprecated)*
