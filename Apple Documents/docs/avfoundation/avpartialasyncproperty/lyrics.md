---
title: "lyrics"
path: /documentation/avfoundation/avpartialasyncproperty/lyrics
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/lyrics
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# lyrics

*Type Property*

The lyrics of the asset in a language suitable for the current locale.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var lyrics: AVAsyncProperty<Root, String?> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading metadata

- [`metadata`](metadata-16qej.md) — The metadata items that an asset contains for all metadata identifiers.
- [`commonMetadata`](commonmetadata-3j3n4.md) — The metadata items that an asset contains for common metadata identifiers.
- [`availableMetadataFormats`](availablemetadataformats-4yiq8.md) — The formats of metadata that an asset contains.
- [`loadMetadata(for:completionHandler:)`](../avasset/loadmetadata(for_completionhandler_)~44ee51.md) — Loads an array of metadata items that the asset contains for the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the creation date of an asset.
