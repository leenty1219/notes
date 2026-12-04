---
title: "metadataItemFilter"
path: /documentation/avfoundation/avassetexportsession/metadataitemfilter
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/metadataitemfilter
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# metadataItemFilter

*Instance Property*

An object the export session uses to filter the metadata items it transfers to the output asset.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var metadataItemFilter: AVMetadataItemFilter? { get set }
```

## Discussion

The default value is `nil`.

## See Also

### Configuring metadata

- [`metadata`](metadata.md) — The metadata an export session writes to the output container file.
