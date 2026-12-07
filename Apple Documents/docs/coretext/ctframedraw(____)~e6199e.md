---
title: "CTFrameDraw(_:_:)"
path: /documentation/coretext/ctframedraw(_:_:)
url: https://developer.apple.com/documentation/coretext/ctframedraw(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFrameDraw(_:_:)

*Function*

Draws an entire frame into a context.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFrameDraw(_ frame: CTFrame, _ context: CGContext)
```

## Parameters

- `frame`: The frame to draw.
- `context`: The context in which to draw the frame.

## Discussion

If both the frame and the context are valid, the frame is drawn in the context. This call can leave the context in any state and does not flush it after the draw operation.
