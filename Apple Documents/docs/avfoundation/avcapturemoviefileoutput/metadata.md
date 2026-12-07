---
title: "metadata"
path: /documentation/avfoundation/avcapturemoviefileoutput/metadata
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/metadata
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# metadata

*Instance Property*

The metadata for the output file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var metadata: [AVMetadataItem]? { get set }
```

## Discussion

This array contains [`AVMetadataItem`](../avmetadataitem.md) objects. You use it to add metadata, such as copyright, creation date, and so on, to the recorded movie file.

## See Also

### Configuring movies

- [`movieFragmentInterval`](moviefragmentinterval.md) — The number of seconds of output that are written per fragment.
