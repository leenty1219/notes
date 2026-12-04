---
title: "localizedAssetPacks(for:)"
path: /documentation/backgroundassets/assetpackmanifest/localizedassetpacks(for:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/localizedassetpacks(for:)
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# localizedAssetPacks(for:)

*Instance Method*

Returns the subset of asset packs in this manifest that are available to download and that best match the specified language.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func localizedAssetPacks(for language: Locale.Language) -> Set<AssetPack>
```

## Parameters

- `language`: The language.

## Return Value

The localized asset packs.

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Discussion

Depending on which languages are available, the returned asset packs’ respective languages may not exactly match the specified language.

## See Also

### Getting localized asset packs

- [`localizedAssetPacks`](localizedassetpacks.md) — The subset of asset packs in this manifest that best match the current preferred languages.
