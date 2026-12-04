---
title: "origin"
path: /documentation/avfoundation/avcaptionregion/origin
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/origin
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# origin

*Instance Property*

The region’s top-left position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var origin: AVCaptionPoint { get }
```

## Discussion

The caption’s origin may not provide undefined [`x`](../avcaptionpoint/x.md) and [`y`](../avcaptionpoint/y.md) values, which indicates the region doesn’t have positioning information for that dimension.

## See Also

### Accessing the location

- [`AVCaptionPoint`](../avcaptionpoint.md) — A structure that defines the origin point for a caption.
