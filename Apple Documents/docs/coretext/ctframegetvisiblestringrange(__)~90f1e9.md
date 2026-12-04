---
title: "CTFrameGetVisibleStringRange(_:)"
path: /documentation/coretext/ctframegetvisiblestringrange(_:)
url: https://developer.apple.com/documentation/coretext/ctframegetvisiblestringrange(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFrameGetVisibleStringRange(_:)

*Function*

Returns the range of characters that actually fit in the frame.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFrameGetVisibleStringRange(_ frame: CTFrame) -> CFRange
```

## Parameters

- `frame`: The frame whose visible character range is returned.

## Return Value

A `CFRange` structure containing the backing store range of characters that fit into the frame, or if the function call is not successful or no characters fit in the frame, an empty range.

## Discussion

This function can be used to cascade frames, because it returns the range of characters that can be seen in the frame. The next frame would start where this frame ends.

## See Also

### Getting Frame Data

- [`CTFrameGetStringRange(_:)`](ctframegetstringrange(__)~0b38b3.md) — Returns the range of characters originally requested to fill the frame.
- [`CTFrameGetPath(_:)`](ctframegetpath(__)~a6bc6d.md) — Returns the path used to create the frame.
- [`CTFrameGetFrameAttributes(_:)`](ctframegetframeattributes(__)~57d2d5.md) — Returns the frame attributes used to create the frame.
