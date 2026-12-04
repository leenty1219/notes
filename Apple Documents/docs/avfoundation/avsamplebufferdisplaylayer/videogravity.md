---
title: "videoGravity"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/videogravity
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/videogravity
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 10.2+, visionOS 1.0+"
---

# videoGravity

*Instance Property*

A value that indicates how the layer displays video within its bounds.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 10.2+, visionOS 1.0+

```swift
var videoGravity: AVLayerVideoGravity { get set }
```

## Discussion

[`AVLayerVideoGravity`](../avlayervideogravity.md) defines the supported video gravities. The default value is [`resizeAspect`](../avlayervideogravity/resizeaspect.md).

## See Also

### Configuring the layer

- [`isReadyForDisplay`](isreadyfordisplay.md) — A Boolean value that indicates whether the first video frame is ready for display.
- [`controlTimebase`](controltimebase.md) — A timebase that determines how the layer interprets timestamps.
- [`AVLayerVideoGravity`](../avlayervideogravity.md) — A structure that defines how a layer displays a player’s visual content within the layer’s bounds.
