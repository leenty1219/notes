---
title: "allowsMagnification"
path: /documentation/avkit/avplayerview/allowsmagnification
url: https://developer.apple.com/documentation/avkit/avplayerview/allowsmagnification
kind: property
module: AVKit
platforms: "macOS 13.0+"
---

# allowsMagnification

*Instance Property*

A Boolean value that indicates whether the magnify gesture changes the video’s view magnification.

**Availability:** macOS 13.0+

```swift
var allowsMagnification: Bool { get set }
```

## Discussion

The default value is `false`. This property only affects whether the magnify gesture triggers magnification. Your app can still programmatically change magnification even when the value of this is `false`, which matches the behavior of [`NSScrollView`](../../appkit/nsscrollview.md).

## See Also

### Magnifying video

- [`magnification`](magnification.md) — The factor by which the video’s view is currently scaled.
- [`setMagnification(_:centeredAt:)`](setmagnification(__centeredat_)~4d8c58.md) — Scales the video’s view by a specified factor, and centers the result on a specified point.
