---
title: "GraphicsContext.FilterOptions"
path: /documentation/swiftui/graphicscontext/filteroptions
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filteroptions
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.FilterOptions

*Structure*

Options that configure a filter that you add to a graphics context.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct FilterOptions
```

## Overview

You can use filter options to configure a [`GraphicsContext.Filter`](filter.md) that you apply to a [`GraphicsContext`](../graphicscontext.md) with the [`addFilter(_:options:)`](addfilter(__options_)~e58ecd.md) method.

## Topics

### Getting filter options

- [`linearColor`](filteroptions/linearcolor.md) — An option that causes the filter to perform calculations in a linear color space.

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

### Filtering

- [`addFilter(_:options:)`](addfilter(__options_)~e58ecd.md) — Adds a filter that applies to subsequent drawing operations.
- [`GraphicsContext.Filter`](filter.md) — A type that applies image processing operations to rendered content.
- [`GraphicsContext.BlurOptions`](bluroptions.md) — Options that configure the graphics context filter that creates blur.
- [`GraphicsContext.ShadowOptions`](shadowoptions.md) — Options that configure the graphics context filter that creates shadows.
