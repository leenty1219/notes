---
title: "GraphicsContext.BlurOptions"
path: /documentation/swiftui/graphicscontext/bluroptions
url: https://developer.apple.com/documentation/swiftui/graphicscontext/bluroptions
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.BlurOptions

*Structure*

Options that configure the graphics context filter that creates blur.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct BlurOptions
```

## Overview

You can use a set of these options when you call [`blur(radius:options:)`](filter/blur(radius_options_)~4f7057.md) to create a [`GraphicsContext.Filter`](filter.md) that adds blur to an object that you draw into a [`GraphicsContext`](../graphicscontext.md).

## Topics

### Getting blur options

- [`dithersResult`](bluroptions/dithersresult.md) — An option that causes the filter to dither the result, to reduce banding.
- [`opaque`](bluroptions/opaque.md) — An option that causes the filter to ensure the result is completely opaque.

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
- [`GraphicsContext.FilterOptions`](filteroptions.md) — Options that configure a filter that you add to a graphics context.
- [`GraphicsContext.ShadowOptions`](shadowoptions.md) — Options that configure the graphics context filter that creates shadows.
