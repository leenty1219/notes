---
title: "metadata"
path: /documentation/avfoundation/avmutablemovietrack/metadata
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/metadata
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# metadata

*Instance Property*

An array of metadata stored by the track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var metadata: [AVMetadataItem] { get set }
```

## See Also

### Accessing metadata

- [`commonMetadata`](commonmetadata.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — An array of metadata formats available for the track.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns metadata items that a track contains for the specified format.
