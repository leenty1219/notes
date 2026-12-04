---
title: "appleITTRight"
path: /documentation/avfoundation/avcaptionregion/appleittright
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/appleittright
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# appleITTRight

*Type Property*

The right region for iTT format captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class var appleITTRight: AVCaptionRegion { get }
```

## Discussion

This region occupies the right 15% of the display area, and it uses a TBRL layout where a line progresses from top to bottom and the block extends from right to left. Lines are right justified.

## See Also

### Accessing defined regions

- [`appleITTTop`](appleitttop.md) — The top region for iTT format captions.
- [`appleITTBottom`](appleittbottom.md) — The bottom region for iTT format captions.
- [`appleITTLeft`](appleittleft.md) — The left region for iTT format captions.
- [`subRipTextBottom`](subriptextbottom.md) — The bottom caption region for SubRip Text (SRT) format captions.
