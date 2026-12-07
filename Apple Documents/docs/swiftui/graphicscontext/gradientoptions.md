---
title: "GraphicsContext.GradientOptions"
path: /documentation/swiftui/graphicscontext/gradientoptions
url: https://developer.apple.com/documentation/swiftui/graphicscontext/gradientoptions
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.GradientOptions

*Structure*

Options that affect the rendering of color gradients.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct GradientOptions
```

## Overview

Use these options to affect how SwiftUI manages a gradient that you create for a [`GraphicsContext.Shading`](shading.md) instance for use in a [`GraphicsContext`](../graphicscontext.md).

## Topics

### Getting gradient options

- [`linearColor`](gradientoptions/linearcolor.md) — An option that interpolates between colors in a linear color space.
- [`mirror`](gradientoptions/mirror.md) — An option that repeats the gradient outside its nominal range, reflecting every other instance.
- [`repeat`](gradientoptions/repeat.md) — An option that repeats the gradient outside its nominal range.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Drawing a path

- [`stroke(_:with:lineWidth:)`](stroke(__with_linewidth_)~243822.md) — Draws a path into the context with a specified line width.
- [`stroke(_:with:style:)`](stroke(__with_style_)~8e494c.md) — Draws a path into the context with a specified stroke style.
- [`fill(_:with:style:)`](fill(__with_style_)~896a40.md) — Draws a path into the context and fills the outlined region.
- [`GraphicsContext.Shading`](shading.md) — A color or pattern that you can use to outline or fill a path.
