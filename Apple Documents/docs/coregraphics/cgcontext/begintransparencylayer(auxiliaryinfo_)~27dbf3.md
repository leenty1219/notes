---
title: "beginTransparencyLayer(auxiliaryInfo:)"
path: /documentation/coregraphics/cgcontext/begintransparencylayer(auxiliaryinfo:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/begintransparencylayer(auxiliaryinfo:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# beginTransparencyLayer(auxiliaryInfo:)

*Instance Method*

Begins a transparency layer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func beginTransparencyLayer(auxiliaryInfo: CFDictionary?)
```

## Parameters

- `auxiliaryInfo`: A dictionary that specifies any additional information, or `NULL`.

## Discussion

Until a corresponding call to [`endTransparencyLayer()`](endtransparencylayer().md), all subsequent drawing operations in the specified context are composited into a fully transparent backdrop (which is treated as a separate destination buffer from the context).

After a call to `CGContextEndTransparencyLayer`, the result is composited into the context using the global alpha and shadow state of the context. This operation respects the clipping region of the context.

After a call to this function, all of the parameters in the graphics state remain unchanged with the exception of the following:

- The global alpha is set to `1`.
- The shadow is turned off.

Ending the transparency layer restores these parameters to their previous values. Core Graphics maintains a transparency layer stack for each context, and transparency layers may be nested.

> **Tip**
>
>  For best performance, make sure that you set the smallest possible clipping area for the objects in the transparency layer prior to calling `CGContextBeginTransparencyLayer`.

## See Also

### Working with Transparency Layers

- [`beginTransparencyLayer(in:auxiliaryInfo:)`](begintransparencylayer(in_auxiliaryinfo_)~32ed64.md) — Begins a transparency layer whose contents are bounded by the specified rectangle.
- [`endTransparencyLayer()`](endtransparencylayer().md) — Ends a transparency layer.
