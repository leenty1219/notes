---
title: "availableMetadataFormats"
path: /documentation/avfoundation/avcomposition/availablemetadataformats
url: https://developer.apple.com/documentation/avfoundation/avcomposition/availablemetadataformats
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# availableMetadataFormats

*Instance Property*

The metadata formats this asset contains.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var availableMetadataFormats: [AVMetadataFormat] { get }
```

## Discussion

Metadata formats may include ID3, iTunes metadata, and so on.

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers for which a value is available.
- [`commonMetadata`](commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the asset’s creation date.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
