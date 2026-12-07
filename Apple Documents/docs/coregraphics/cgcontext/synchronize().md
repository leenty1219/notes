---
title: "synchronize()"
path: /documentation/coregraphics/cgcontext/synchronize()
url: https://developer.apple.com/documentation/coregraphics/cgcontext/synchronize()
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# synchronize()

*Instance Method*

Marks a window context for update.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func synchronize()
```

## Discussion

When you call this function, all drawing operations since the last update are flushed at the next regular opportunity. Under normal conditions, you do not need to call this function.

## See Also

### Managing a Graphics Context

- [`flush()`](flush().md) — Forces all pending drawing operations in a window context to be rendered immediately to the destination device.
- [`setBlendMode(_:)`](setblendmode(__)~634c56.md) — Sets how sample values are composited by a graphics context.
- [`CGBlendMode`](../cgblendmode.md) — Compositing operations for images.
- [`setRenderingIntent(_:)`](setrenderingintent(__)~33c1b0.md) — Sets the rendering intent in the current graphics state.
