---
title: "appleITTLeft"
path: /documentation/avfoundation/avcaptionregion/appleittleft
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/appleittleft
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# appleITTLeft

*Type Property*

The left region for iTT format captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class var appleITTLeft: AVCaptionRegion { get }
```

## Discussion

This region occupies the left 15% of the display area, and it uses a TBRL layout where a line progresses from top to bottom and the block extends from right to left. Lines are left justified.

## See Also

### Accessing defined regions

- [`appleITTTop`](appleitttop.md) — The top region for iTT format captions.
- [`appleITTBottom`](appleittbottom.md) — The bottom region for iTT format captions.
- [`appleITTRight`](appleittright.md) — The right region for iTT format captions.
- [`subRipTextBottom`](subriptextbottom.md) — The bottom caption region for SubRip Text (SRT) format captions.
