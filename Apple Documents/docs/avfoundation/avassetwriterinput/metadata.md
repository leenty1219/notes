---
title: "metadata"
path: /documentation/avfoundation/avassetwriterinput/metadata
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/metadata
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# metadata

*Instance Property*

The track-level metadata to write to the output.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var metadata: [AVMetadataItem] { get set }
```

## Discussion

You can’t set this property after writing starts.
