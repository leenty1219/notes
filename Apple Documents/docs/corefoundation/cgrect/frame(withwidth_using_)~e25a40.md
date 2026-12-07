---
title: "frame(withWidth:using:)"
path: /documentation/corefoundation/cgrect/frame(withwidth:using:)
url: https://developer.apple.com/documentation/corefoundation/cgrect/frame(withwidth:using:)
kind: method
module: Core Foundation
platforms: "macOS 10.9+, Swift 4.0+"
---

# frame(withWidth:using:)

*Instance Method*

Draws a frame around the inside of this rect in the current NSGraphicsContext in the context’s fill color The compositing operation of the fill defaults to the context’s compositing operation, not necessarily using `.copy` like `NSFrameRect()`.

**Availability:** macOS 10.9+, Swift 4.0+

```swift
func frame(withWidth width: CGFloat = 1.0, using operation: NSCompositingOperation = NSGraphicsContext.current?.compositingOperation ?? .sourceOver)
```

## Discussion

> **Precondition**
>
> There must be a set current NSGraphicsContext.
