---
title: "CTFrameGetFrameAttributes(_:)"
path: /documentation/coretext/ctframegetframeattributes(_:)
url: https://developer.apple.com/documentation/coretext/ctframegetframeattributes(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFrameGetFrameAttributes(_:)

*Function*

Returns the frame attributes used to create the frame.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFrameGetFrameAttributes(_ frame: CTFrame) -> CFDictionary?
```

## Parameters

- `frame`: The frame whose attributes are returned.

## Return Value

A reference to a CFDictionary object containing the frame attributes that were used to create the frame, or, if the frame was created without any frame attributes, `NULL`.

## Discussion

You can create a frame with an attributes dictionary to control various aspects of the framing process. These attributes are different from the ones used to create an attributed string.

## See Also

### Getting Frame Data

- [`CTFrameGetStringRange(_:)`](ctframegetstringrange(__)~0b38b3.md) — Returns the range of characters originally requested to fill the frame.
- [`CTFrameGetVisibleStringRange(_:)`](ctframegetvisiblestringrange(__)~90f1e9.md) — Returns the range of characters that actually fit in the frame.
- [`CTFrameGetPath(_:)`](ctframegetpath(__)~a6bc6d.md) — Returns the path used to create the frame.
