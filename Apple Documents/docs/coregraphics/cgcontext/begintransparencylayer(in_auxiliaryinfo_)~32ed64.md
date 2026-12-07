---
title: "beginTransparencyLayer(in:auxiliaryInfo:)"
path: /documentation/coregraphics/cgcontext/begintransparencylayer(in:auxiliaryinfo:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/begintransparencylayer(in:auxiliaryinfo:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# beginTransparencyLayer(in:auxiliaryInfo:)

*Instance Method*

Begins a transparency layer whose contents are bounded by the specified rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func beginTransparencyLayer(in rect: CGRect, auxiliaryInfo auxInfo: CFDictionary?)
```

## Parameters

- `rect`: The rectangle, specified in user space, that bounds the transparency layer.
- `auxInfo`: A dictionary that specifies any additional information, or `nil`.

## Discussion

This function is identical to [`beginTransparencyLayer(auxiliaryInfo:)`](begintransparencylayer(auxiliaryinfo_)~27dbf3.md) except that the content of the transparency layer is within the bounds of the provided rectangle.

## See Also

### Working with Transparency Layers

- [`beginTransparencyLayer(auxiliaryInfo:)`](begintransparencylayer(auxiliaryinfo_)~27dbf3.md) — Begins a transparency layer.
- [`endTransparencyLayer()`](endtransparencylayer().md) — Ends a transparency layer.
