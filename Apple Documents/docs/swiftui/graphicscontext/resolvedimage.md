---
title: "GraphicsContext.ResolvedImage"
path: /documentation/swiftui/graphicscontext/resolvedimage
url: https://developer.apple.com/documentation/swiftui/graphicscontext/resolvedimage
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.ResolvedImage

*Structure*

An image resolved to a particular environment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ResolvedImage
```

## Overview

You resolve an [`Image`](../image.md) in preparation for drawing it into a context, either manually by calling [`resolve(_:)`](resolve(__)-898z6~a55bd2.md), or automatically when calling [`draw(_:in:style:)`](draw(__in_style_)-blhz~588a4b.md) or [`draw(_:at:anchor:)`](draw(__at_anchor_)-1z5wt~a17ade.md). The resolved image takes into account environment values like the display resolution and current color scheme.

## Topics

### Getting the image properties

- [`size`](resolvedimage/size.md) — The size of the image.
- [`baseline`](resolvedimage/baseline.md) — The distance from the top of the image to its baseline.
- [`shading`](resolvedimage/shading.md) — An optional shading to fill the image with.

## See Also

### Resolving a drawn entity

- [`resolve(_:)`](resolve(__)~bc00b9.md) — Gets a version of an image that’s fixed with the current values of the graphics context’s environment.
- [`resolveSymbol(id:)`](resolvesymbol(id_)~8b1315.md) — Gets the identified child view as a resolved symbol, if the view exists.
- [`GraphicsContext.ResolvedSymbol`](resolvedsymbol.md) — A static sequence of drawing operations that may be drawn multiple times, preserving their resolution independence.
- [`GraphicsContext.ResolvedText`](resolvedtext.md) — A text view resolved to a particular environment.
