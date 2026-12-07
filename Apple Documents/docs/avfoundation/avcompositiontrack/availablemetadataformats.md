---
title: "availableMetadataFormats"
path: /documentation/avfoundation/avcompositiontrack/availablemetadataformats
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/availablemetadataformats
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# availableMetadataFormats

*Instance Property*

An array of metadata formats available for the track.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var availableMetadataFormats: [AVMetadataFormat] { get }
```

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers that have a value.
- [`commonMetadata`](commonmetadata.md) — An array of metadata items for all common metadata keys that have a value.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns metadata items that a track contains for the specified format.
