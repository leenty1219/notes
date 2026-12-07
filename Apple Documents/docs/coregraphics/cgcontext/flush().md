---
title: "flush()"
path: /documentation/coregraphics/cgcontext/flush()
url: https://developer.apple.com/documentation/coregraphics/cgcontext/flush()
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# flush()

*Instance Method*

Forces all pending drawing operations in a window context to be rendered immediately to the destination device.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func flush()
```

## Discussion

When you call this function, Core Graphics immediately flushes the current drawing to the destination device (for example, a screen). Because the system software flushes a context automatically at the appropriate times, calling this function could have an adverse effect on performance. Under normal conditions, you do not need to call this function.

## See Also

### Managing a Graphics Context

- [`synchronize()`](synchronize().md) — Marks a window context for update.
- [`setBlendMode(_:)`](setblendmode(__)~634c56.md) — Sets how sample values are composited by a graphics context.
- [`CGBlendMode`](../cgblendmode.md) — Compositing operations for images.
- [`setRenderingIntent(_:)`](setrenderingintent(__)~33c1b0.md) — Sets the rendering intent in the current graphics state.
