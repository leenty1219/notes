---
title: "AVDisplayDynamicRange.high"
path: /documentation/avkit/avdisplaydynamicrange/high
url: https://developer.apple.com/documentation/avkit/avdisplaydynamicrange/high
kind: case
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# AVDisplayDynamicRange.high

*Case*

Defines a high dynamic range. Allows video content to use extended dynamic range if it has dynamic range content.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
case high
```

## See Also

### Dynamic ranges

- [`AVDisplayDynamicRange.automatic`](automatic.md) — Defines an automatic dynamic range. Indicates that the dynamic range will be set automatically.
- [`AVDisplayDynamicRange.standard`](standard.md) — Defines a standard dynamic range. Restricts the video content dynamic range to the standard range regardless of the actual range of the video content.
- [`AVDisplayDynamicRange.constrainedHigh`](constrainedhigh.md) — Defines a constrained high dynamic range. Allows for constrained High Dynamic Range (HDR) video content which is useful for mixing HDR and Standard Dynamic Range (SDR) content.
