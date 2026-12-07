---
title: "resolve(_:)"
path: /documentation/swiftui/graphicscontext/resolve(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/resolve(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# resolve(_:)

*Instance Method*

Gets a version of an image that’s fixed with the current values of the graphics context’s environment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func resolve(_ image: Image) -> GraphicsContext.ResolvedImage
```

## Parameters

- `image`: The [`Image`](../image.md) to resolve.

## Return Value

An image that’s resolved into the current context’s environment, taking into account environment values like the display resolution and current color scheme.

## Discussion

You can measure the resolved image by looking at its [`size`](resolvedimage/size.md) and [`baseline`](resolvedimage/baseline.md) properties. You can draw the resolved image with the context’s [`draw(_:in:style:)`](draw(__in_style_)-7rvee~005cae.md) or [`draw(_:at:anchor:)`](draw(__at_anchor_)-1z5wt~a17ade.md) method.

## See Also

### Resolving a drawn entity

- [`resolveSymbol(id:)`](resolvesymbol(id_)~8b1315.md) — Gets the identified child view as a resolved symbol, if the view exists.
- [`GraphicsContext.ResolvedSymbol`](resolvedsymbol.md) — A static sequence of drawing operations that may be drawn multiple times, preserving their resolution independence.
- [`GraphicsContext.ResolvedImage`](resolvedimage.md) — An image resolved to a particular environment.
- [`GraphicsContext.ResolvedText`](resolvedtext.md) — A text view resolved to a particular environment.
