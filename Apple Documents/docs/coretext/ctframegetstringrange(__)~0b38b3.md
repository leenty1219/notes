---
title: "CTFrameGetStringRange(_:)"
path: /documentation/coretext/ctframegetstringrange(_:)
url: https://developer.apple.com/documentation/coretext/ctframegetstringrange(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFrameGetStringRange(_:)

*Function*

Returns the range of characters originally requested to fill the frame.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFrameGetStringRange(_ frame: CTFrame) -> CFRange
```

## Parameters

- `frame`: The frame whose character range is returned.

## Return Value

A `CFRange` structure containing the backing store range of characters that were originally requested to fill the frame, or, if the function call is not successful, an empty range.

## See Also

### Getting Frame Data

- [`CTFrameGetVisibleStringRange(_:)`](ctframegetvisiblestringrange(__)~90f1e9.md) — Returns the range of characters that actually fit in the frame.
- [`CTFrameGetPath(_:)`](ctframegetpath(__)~a6bc6d.md) — Returns the path used to create the frame.
- [`CTFrameGetFrameAttributes(_:)`](ctframegetframeattributes(__)~57d2d5.md) — Returns the frame attributes used to create the frame.
