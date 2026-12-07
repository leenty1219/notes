---
title: "FillStyle"
path: /documentation/swiftui/fillstyle
url: https://developer.apple.com/documentation/swiftui/fillstyle
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# FillStyle

*Structure*

A style for rasterizing vector shapes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct FillStyle
```

## Topics

### Creating a fill style

- [`init(eoFill:antialiased:)`](fillstyle/init(eofill_antialiased_)~7f6a45.md) — Creates a new fill style with the specified settings.

### Setting fill style properties

- [`isEOFilled`](fillstyle/iseofilled.md) — A Boolean value that indicates whether to use the even-odd rule when rendering a shape.
- [`isAntialiased`](fillstyle/isantialiased.md) — A Boolean value that indicates whether to apply antialiasing to the edges of a shape.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Defining shape behavior

- [`ShapeView`](shapeview.md) — A view that provides a shape that you can use for drawing operations.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`AnyShape`](anyshape.md) — A type-erased shape value.
- [`ShapeRole`](shaperole.md) — Ways of styling a shape.
- [`StrokeStyle`](strokestyle.md) — The characteristics of a stroke that traces a path.
- [`StrokeShapeView`](strokeshapeview.md) — A shape provider that strokes its shape.
- [`StrokeBorderShapeView`](strokebordershapeview.md) — A shape provider that strokes the border of its shape.
- [`FillShapeView`](fillshapeview.md) — A shape provider that fills its shape.
