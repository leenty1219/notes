---
title: "GraphicsContext.ResolvedText"
path: /documentation/swiftui/graphicscontext/resolvedtext
url: https://developer.apple.com/documentation/swiftui/graphicscontext/resolvedtext
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.ResolvedText

*Structure*

A text view resolved to a particular environment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ResolvedText
```

## Overview

You resolve a [`Text`](../text.md) view in preparation for drawing it into a context, either manually by calling [`resolve(_:)`](resolve(__)-4dx65~2d131d.md) or automatically when calling [`draw(_:in:)`](draw(__in_)-5opqf~46bf52.md) or [`draw(_:at:anchor:)`](draw(__at_anchor_)-5dgmd~8103d4.md). The resolved text view takes into account environment values like the display resolution and current color scheme.

## Topics

### Getting the text properties

- [`firstBaseline(in:)`](resolvedtext/firstbaseline(in_)~ebd05b.md) — Gets the distance from the first line’s ascender to its baseline.
- [`lastBaseline(in:)`](resolvedtext/lastbaseline(in_)~5b562a.md) — Gets the distance from the first line’s ascender to the last line’s baseline.
- [`measure(in:)`](resolvedtext/measure(in_)~c33ebb.md) — Measures the size of the resolved text for a given area into which the text should be placed.
- [`shading`](resolvedtext/shading.md) — The shading to fill uncolored text regions with.

## See Also

### Resolving a drawn entity

- [`resolve(_:)`](resolve(__)~bc00b9.md) — Gets a version of an image that’s fixed with the current values of the graphics context’s environment.
- [`resolveSymbol(id:)`](resolvesymbol(id_)~8b1315.md) — Gets the identified child view as a resolved symbol, if the view exists.
- [`GraphicsContext.ResolvedSymbol`](resolvedsymbol.md) — A static sequence of drawing operations that may be drawn multiple times, preserving their resolution independence.
- [`GraphicsContext.ResolvedImage`](resolvedimage.md) — An image resolved to a particular environment.
