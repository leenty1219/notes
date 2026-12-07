---
title: "playerLayer"
path: /documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/playerlayer
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/playerlayer
kind: property
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# playerLayer

*Instance Property*

The presenting player layer.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var playerLayer: AVPlayerLayer? { get }
```

## Discussion

This value is `nil` if the content source doesn’t represent a player layer.

## See Also

### Accessing the presentation layer

- [`sampleBufferDisplayLayer`](samplebufferdisplaylayer.md) — The presenting sample buffer display layer.
