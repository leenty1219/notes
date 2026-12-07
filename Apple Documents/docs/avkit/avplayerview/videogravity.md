---
title: "videoGravity"
path: /documentation/avkit/avplayerview/videogravity
url: https://developer.apple.com/documentation/avkit/avplayerview/videogravity
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# videoGravity

*Instance Property*

A value that determines how the player view displays video content within its bounds.

**Availability:** macOS 10.10+

```swift
var videoGravity: AVLayerVideoGravity { get set }
```

## Discussion

The video gravity determines how the player view scales or stretches the video content within the player view’s bounds. The player view supports the following video gravity values:

- [`resizeAspect`](../../avfoundation/avlayervideogravity/resizeaspect.md)
- [`resizeAspectFill`](../../avfoundation/avlayervideogravity/resizeaspectfill.md)
- [`resize`](../../avfoundation/avlayervideogravity/resize.md)

The default value is [`resizeAspect`](../../avfoundation/avlayervideogravity/resizeaspect.md).

This property is animatable.

## See Also

### Customizing the video presentation

- [`isReadyForDisplay`](isreadyfordisplay.md) — A Boolean value that indicates whether the current player item’s first video frame is ready for display.
- [`videoBounds`](videobounds.md) — The current size and position of the video image that displays within the player view’s bounds.
