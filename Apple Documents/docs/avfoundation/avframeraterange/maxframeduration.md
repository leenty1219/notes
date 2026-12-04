---
title: "maxFrameDuration"
path: /documentation/avfoundation/avframeraterange/maxframeduration
url: https://developer.apple.com/documentation/avfoundation/avframeraterange/maxframeduration
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# maxFrameDuration

*Instance Property*

The maximum frame duration supported by the range.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var maxFrameDuration: CMTime { get }
```

## Discussion

This value is the reciprocal of [`minFrameRate`](minframerate.md), and expresses the minimum frame rate as a duration.

## See Also

### Accessing properties

- [`maxFrameRate`](maxframerate.md) — The maximum frame rate supported by the range.
- [`minFrameDuration`](minframeduration.md) — The minimum frame duration supported by the range.
- [`minFrameRate`](minframerate.md) — The minimum frame rate supported by the range.
