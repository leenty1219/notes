---
title: "lyrics"
path: /documentation/avfoundation/avcomposition/lyrics
url: https://developer.apple.com/documentation/avfoundation/avcomposition/lyrics
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# lyrics

*Instance Property*

The lyrics of the asset in a language suitable for the current locale.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var lyrics: String? { get }
```

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers for which a value is available.
- [`commonMetadata`](commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — The metadata formats this asset contains.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the asset’s creation date.
