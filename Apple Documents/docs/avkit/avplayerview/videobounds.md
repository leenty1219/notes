---
title: "videoBounds"
path: /documentation/avkit/avplayerview/videobounds
url: https://developer.apple.com/documentation/avkit/avplayerview/videobounds
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# videoBounds

*Instance Property*

The current size and position of the video image that displays within the player view’s bounds.

**Availability:** macOS 10.10+

```swift
var videoBounds: NSRect { get }
```

## Discussion

Use this property to determine the display dimensions of the video image within the player view’s bounds. The size and position of this rectangle depend on the aspect ratio of the media (like 16:9 or 4:3), the player view’s [`bounds`](../../appkit/nsview/bounds.md), and its [`controlsStyle`](controlsstyle.md).

## See Also

### Customizing the video presentation

- [`isReadyForDisplay`](isreadyfordisplay.md) — A Boolean value that indicates whether the current player item’s first video frame is ready for display.
- [`videoGravity`](videogravity.md) — A value that determines how the player view displays video content within its bounds.
