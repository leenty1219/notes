---
title: "setBlendMode(_:)"
path: /documentation/coregraphics/cgcontext/setblendmode(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setblendmode(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setBlendMode(_:)

*Instance Method*

Sets how sample values are composited by a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setBlendMode(_ mode: CGBlendMode)
```

## Parameters

- `mode`: A blend mode. See [`CGBlendMode`](../cgblendmode.md) for a list of the constants you can supply.

## See Also

### Managing a Graphics Context

- [`flush()`](flush().md) — Forces all pending drawing operations in a window context to be rendered immediately to the destination device.
- [`synchronize()`](synchronize().md) — Marks a window context for update.
- [`CGBlendMode`](../cgblendmode.md) — Compositing operations for images.
- [`setRenderingIntent(_:)`](setrenderingintent(__)~33c1b0.md) — Sets the rendering intent in the current graphics state.
