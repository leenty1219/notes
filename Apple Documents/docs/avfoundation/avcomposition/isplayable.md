---
title: "isPlayable"
path: /documentation/avfoundation/avcomposition/isplayable
url: https://developer.apple.com/documentation/avfoundation/avcomposition/isplayable
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# isPlayable

*Instance Property*

A Boolean value that indicates whether the asset has playable content.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var isPlayable: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) if you can use the composition to create an [`AVPlayerItem`](../avplayeritem.md).

## See Also

### Determining suitability

- [`isReadable`](isreadable.md) — A Boolean value that indicates whether you can extract the asset’s media data using an asset reader.
- [`isExportable`](isexportable.md) — A Boolean value that indicates whether you can export this asset using an export session.
- [`isComposable`](iscomposable.md) — A Boolean value that indicates whether you can use the asset as a segment of a composition track.
- [`isCompatibleWithAirPlayVideo`](iscompatiblewithairplayvideo.md) — A Boolean value that indicates whether the asset is compatible with AirPlay Video.
- [`isCompatibleWithSavedPhotosAlbum`](iscompatiblewithsavedphotosalbum.md) — A Boolean value that indicates whether you can write the composition to the Saved Photos album.
