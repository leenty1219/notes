---
title: "videoGravity"
path: /documentation/avfoundation/avcapturevideopreviewlayer/videogravity
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/videogravity
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# videoGravity

*Instance Property*

A value that indicates how the layer displays video content within its bounds.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var videoGravity: AVLayerVideoGravity { get set }
```

## Discussion

Options are [`resizeAspect`](../avlayervideogravity/resizeaspect.md), [`resizeAspectFill`](../avlayervideogravity/resizeaspectfill.md), and [`resize`](../avlayervideogravity/resize.md). The default is [`resizeAspect`](../avlayervideogravity/resizeaspect.md).

This property is animatable.

## See Also

### Layer configuration

- [`isPreviewing`](ispreviewing.md) — A Boolean value that indicates whether the layer is rendering video frames from its source.
