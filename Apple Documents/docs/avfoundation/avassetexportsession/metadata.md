---
title: "metadata"
path: /documentation/avfoundation/avassetexportsession/metadata
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/metadata
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# metadata

*Instance Property*

The metadata an export session writes to the output container file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var metadata: [AVMetadataItem]? { get set }
```

## See Also

### Configuring metadata

- [`metadataItemFilter`](metadataitemfilter.md) — An object the export session uses to filter the metadata items it transfers to the output asset.
