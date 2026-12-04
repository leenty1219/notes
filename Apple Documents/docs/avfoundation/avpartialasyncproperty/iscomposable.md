---
title: "isComposable"
path: /documentation/avfoundation/avpartialasyncproperty/iscomposable
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/iscomposable
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# isComposable

*Type Property*

A Boolean value that indicates whether you can use the asset in a media composition.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var isComposable: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading suitability

- [`isPlayable`](isplayable-45h5v.md) — A Boolean value that indicates whether an asset contains playable content.
- [`isExportable`](isexportable.md) — A Boolean value that indicates whether you can export an asset using an export session.
- [`isReadable`](isreadable.md) — A Boolean value that indicates whether you can extract the asset’s media data using an asset reader.
- [`isCompatibleWithAirPlayVideo`](iscompatiblewithairplayvideo.md) — A Boolean value that indicates whether the asset is compatible with AirPlay Video.
- [`isCompatibleWithSavedPhotosAlbum`](iscompatiblewithsavedphotosalbum.md) — A Boolean value that indicates whether you can write the asset to the Saved Photos album.
