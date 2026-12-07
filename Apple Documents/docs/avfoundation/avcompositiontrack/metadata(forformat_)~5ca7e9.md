---
title: "metadata(forFormat:)"
path: /documentation/avfoundation/avcompositiontrack/metadata(forformat:)
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/metadata(forformat:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# metadata(forFormat:)

*Instance Method*

Returns metadata items that a track contains for the specified format.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func metadata(forFormat format: AVMetadataFormat) -> [AVMetadataItem]
```

## Parameters

- `format`: The format of the metadata items to retrieve.

## Return Value

An array of metadata items matching the specified format, or an empty array if none are found.

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers that have a value.
- [`commonMetadata`](commonmetadata.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — An array of metadata formats available for the track.
