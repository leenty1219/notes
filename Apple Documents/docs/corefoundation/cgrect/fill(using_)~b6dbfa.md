---
title: "fill(using:)"
path: /documentation/corefoundation/cgrect/fill(using:)
url: https://developer.apple.com/documentation/corefoundation/cgrect/fill(using:)
kind: method
module: Core Foundation
platforms: "macOS 10.9+, Swift 4.0+"
---

# fill(using:)

*Instance Method*

Fills this rect in the current NSGraphicsContext in the context’s fill color. The compositing operation of the fill defaults to the context’s compositing operation, not necessarily using `.copy` like `NSRectFill()`.

**Availability:** macOS 10.9+, Swift 4.0+

```swift
func fill(using operation: NSCompositingOperation = NSGraphicsContext.current?.compositingOperation ?? .sourceOver)
```

## Discussion

> **Precondition**
>
> There must be a set current NSGraphicsContext.
