---
title: "assetPack(withID:)"
path: /documentation/backgroundassets/assetpackmanifest/assetpack(withid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/assetpack(withid:)
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# assetPack(withID:)

*Instance Method*

Returns the asset pack in this manifest with the given ID.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func assetPack(withID id: String) -> AssetPack?
```

## Parameters

- `id`: The asset pack’s ID.

## Return Value

The asset pack, if it could be found in this manifest; otherwise, `nil`.

## See Also

### Getting asset packs

- [`assetPacks`](assetpacks.md) — The asset packs in this manifest that are available to download.
