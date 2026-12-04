---
title: "minFrameDuration"
path: /documentation/avfoundation/avframeraterange/minframeduration
url: https://developer.apple.com/documentation/avfoundation/avframeraterange/minframeduration
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# minFrameDuration

*Instance Property*

The minimum frame duration supported by the range.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var minFrameDuration: CMTime { get }
```

## Discussion

This value is the reciprocal of [`maxFrameRate`](maxframerate.md), and expresses the maximum frame rate as a duration.

## See Also

### Accessing properties

- [`maxFrameDuration`](maxframeduration.md) — The maximum frame duration supported by the range.
- [`maxFrameRate`](maxframerate.md) — The maximum frame rate supported by the range.
- [`minFrameRate`](minframerate.md) — The minimum frame rate supported by the range.
