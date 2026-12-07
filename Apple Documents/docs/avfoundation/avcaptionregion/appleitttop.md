---
title: "appleITTTop"
path: /documentation/avfoundation/avcaptionregion/appleitttop
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/appleitttop
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# appleITTTop

*Type Property*

The top region for iTT format captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class var appleITTTop: AVCaptionRegion { get }
```

## Discussion

This region is available when working with iTT captions. It occupies the top 15% of the display area, and it uses a LRTB layout where a line progresses from left to right and the block extends from top to bottom. Lines are top justified.

## See Also

### Accessing defined regions

- [`appleITTBottom`](appleittbottom.md) — The bottom region for iTT format captions.
- [`appleITTLeft`](appleittleft.md) — The left region for iTT format captions.
- [`appleITTRight`](appleittright.md) — The right region for iTT format captions.
- [`subRipTextBottom`](subriptextbottom.md) — The bottom caption region for SubRip Text (SRT) format captions.
