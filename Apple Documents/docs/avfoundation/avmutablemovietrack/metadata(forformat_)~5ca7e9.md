---
title: "metadata(forFormat:)"
path: /documentation/avfoundation/avmutablemovietrack/metadata(forformat:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/metadata(forformat:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# metadata(forFormat:)

*Instance Method*

Returns metadata items that a track contains for the specified format.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func metadata(forFormat format: AVMetadataFormat) -> [AVMetadataItem]
```

## Parameters

- `format`: The format of the metadata items to retrieve.

## Return Value

An array of metadata items matching the specified format, or an empty array if none are found.

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata stored by the track.
- [`commonMetadata`](commonmetadata.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — An array of metadata formats available for the track.
