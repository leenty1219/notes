---
title: "availableMetadataFormats"
path: /documentation/avfoundation/avpartialasyncproperty/availablemetadataformats-4yiq8
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/availablemetadataformats-4yiq8
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# availableMetadataFormats

*Type Property*

The formats of metadata that an asset contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var availableMetadataFormats: AVAsyncProperty<Root, [AVMetadataFormat]> { get }
```

## Mentioned in

- [Retrieving media metadata](../retrieving-media-metadata.md)

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading metadata

- [`metadata`](metadata-16qej.md) — The metadata items that an asset contains for all metadata identifiers.
- [`commonMetadata`](commonmetadata-3j3n4.md) — The metadata items that an asset contains for common metadata identifiers.
- [`loadMetadata(for:completionHandler:)`](../avasset/loadmetadata(for_completionhandler_)~44ee51.md) — Loads an array of metadata items that the asset contains for the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the creation date of an asset.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
