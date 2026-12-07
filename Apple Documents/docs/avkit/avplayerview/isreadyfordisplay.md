---
title: "isReadyForDisplay"
path: /documentation/avkit/avplayerview/isreadyfordisplay
url: https://developer.apple.com/documentation/avkit/avplayerview/isreadyfordisplay
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# isReadyForDisplay

*Instance Property*

A Boolean value that indicates whether the current player item’s first video frame is ready for display.

**Availability:** macOS 10.10+

```swift
var isReadyForDisplay: Bool { get }
```

## Discussion

This property value is key-value observable.

## See Also

### Customizing the video presentation

- [`videoBounds`](videobounds.md) — The current size and position of the video image that displays within the player view’s bounds.
- [`videoGravity`](videogravity.md) — A value that determines how the player view displays video content within its bounds.
