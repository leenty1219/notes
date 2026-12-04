---
title: "localizedAssetPacks"
path: /documentation/backgroundassets/assetpackmanifest/localizedassetpacks
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/localizedassetpacks
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# localizedAssetPacks

*Instance Property*

The subset of asset packs in this manifest that best match the current preferred languages.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var localizedAssetPacks: Set<AssetPack> { get }
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## See Also

### Getting localized asset packs

- [`localizedAssetPacks(for:)`](localizedassetpacks(for_)~724e9d.md) — Returns the subset of asset packs in this manifest that are available to download and that best match the specified language.
