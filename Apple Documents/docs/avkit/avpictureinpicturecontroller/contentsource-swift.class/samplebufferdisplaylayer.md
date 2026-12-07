---
title: "sampleBufferDisplayLayer"
path: /documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/samplebufferdisplaylayer
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/samplebufferdisplaylayer
kind: property
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# sampleBufferDisplayLayer

*Instance Property*

The presenting sample buffer display layer.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var sampleBufferDisplayLayer: AVSampleBufferDisplayLayer? { get }
```

## Discussion

This value is `nil` if the content source doesn’t represent a sample buffer display layer.

## See Also

### Accessing the presentation layer

- [`playerLayer`](playerlayer.md) — The presenting player layer.
