---
title: "GraphicsContext.ClipOptions"
path: /documentation/swiftui/graphicscontext/clipoptions
url: https://developer.apple.com/documentation/swiftui/graphicscontext/clipoptions
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.ClipOptions

*Structure*

Options that affect the use of clip shapes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct ClipOptions
```

## Overview

Use these options to affect how SwiftUI interprets a clip shape when you call [`clip(to:style:options:)`](clip(to_style_options_)~fe23be.md) to add a path to the array of clip shapes, or when you call [`clipToLayer(opacity:options:content:)`](cliptolayer(opacity_options_content_)~bf4080.md) to add a clipping layer.

## Topics

### Getting clip options

- [`inverse`](clipoptions/inverse.md) — An option to invert the shape or layer alpha as the clip mask.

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

### Masking

- [`clip(to:style:options:)`](clip(to_style_options_)~fe23be.md) — Adds a path to the context’s array of clip shapes.
- [`clipToLayer(opacity:options:content:)`](cliptolayer(opacity_options_content_)~bf4080.md) — Adds a clip shape that you define in a new layer to the context’s array of clip shapes.
- [`clipBoundingRect`](clipboundingrect.md) — The bounding rectangle of the intersection of all current clip shapes in the current user space.
