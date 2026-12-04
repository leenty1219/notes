---
title: "AVDisplayDynamicRange.standard"
path: /documentation/avkit/avdisplaydynamicrange/standard
url: https://developer.apple.com/documentation/avkit/avdisplaydynamicrange/standard
kind: case
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# AVDisplayDynamicRange.standard

*Case*

Defines a standard dynamic range. Restricts the video content dynamic range to the standard range regardless of the actual range of the video content.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
case standard
```

## See Also

### Dynamic ranges

- [`AVDisplayDynamicRange.automatic`](automatic.md) — Defines an automatic dynamic range. Indicates that the dynamic range will be set automatically.
- [`AVDisplayDynamicRange.constrainedHigh`](constrainedhigh.md) — Defines a constrained high dynamic range. Allows for constrained High Dynamic Range (HDR) video content which is useful for mixing HDR and Standard Dynamic Range (SDR) content.
- [`AVDisplayDynamicRange.high`](high.md) — Defines a high dynamic range. Allows video content to use extended dynamic range if it has dynamic range content.
