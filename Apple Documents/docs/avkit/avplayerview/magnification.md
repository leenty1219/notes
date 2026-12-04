---
title: "magnification"
path: /documentation/avkit/avplayerview/magnification
url: https://developer.apple.com/documentation/avkit/avplayerview/magnification
kind: property
module: AVKit
platforms: "macOS 13.0+"
---

# magnification

*Instance Property*

The factor by which the video’s view is currently scaled.

**Availability:** macOS 13.0+

```swift
var magnification: CGFloat { get set }
```

## Discussion

The supported magnification range is `1.0` to `64.0`. The system zooms using nearest neighbor interpolation after it scales the content past a certain factor.

The default value is `1.0`.

## See Also

### Magnifying video

- [`allowsMagnification`](allowsmagnification.md) — A Boolean value that indicates whether the magnify gesture changes the video’s view magnification.
- [`setMagnification(_:centeredAt:)`](setmagnification(__centeredat_)~4d8c58.md) — Scales the video’s view by a specified factor, and centers the result on a specified point.
