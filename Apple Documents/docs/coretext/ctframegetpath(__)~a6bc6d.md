---
title: "CTFrameGetPath(_:)"
path: /documentation/coretext/ctframegetpath(_:)
url: https://developer.apple.com/documentation/coretext/ctframegetpath(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFrameGetPath(_:)

*Function*

Returns the path used to create the frame.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFrameGetPath(_ frame: CTFrame) -> CGPath
```

## Parameters

- `frame`: The frame whose path is returned.

## See Also

### Getting Frame Data

- [`CTFrameGetStringRange(_:)`](ctframegetstringrange(__)~0b38b3.md) — Returns the range of characters originally requested to fill the frame.
- [`CTFrameGetVisibleStringRange(_:)`](ctframegetvisiblestringrange(__)~90f1e9.md) — Returns the range of characters that actually fit in the frame.
- [`CTFrameGetFrameAttributes(_:)`](ctframegetframeattributes(__)~57d2d5.md) — Returns the frame attributes used to create the frame.
