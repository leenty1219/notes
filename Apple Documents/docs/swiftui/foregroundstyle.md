---
title: "ForegroundStyle"
path: /documentation/swiftui/foregroundstyle
url: https://developer.apple.com/documentation/swiftui/foregroundstyle
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ForegroundStyle

*Structure*

The foreground style in the current context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct ForegroundStyle
```

## Overview

You can also use [`foreground`](shapestyle/foreground.md) to construct this style.

## Topics

### Creating a foreground style

- [`init()`](foregroundstyle/init().md) — Creates a foreground style instance.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`ShapeStyle`](shapestyle.md) — A color or pattern to use when rendering a shape.

## See Also

### Supporting types

- [`AngularGradient`](angulargradient.md) — An angular gradient.
- [`EllipticalGradient`](ellipticalgradient.md) — A radial gradient that draws an ellipse.
- [`LinearGradient`](lineargradient.md) — A linear gradient.
- [`RadialGradient`](radialgradient.md) — A radial gradient.
- [`Material`](material.md) — A background material type.
- [`ImagePaint`](imagepaint.md) — A shape style that fills a shape by repeating a region of an image.
- [`HierarchicalShapeStyle`](hierarchicalshapestyle.md) — A shape style that maps to one of the numbered content styles.
- [`HierarchicalShapeStyleModifier`](hierarchicalshapestylemodifier.md) — Styles that you can apply to hierarchical shapes.
- [`BackgroundStyle`](backgroundstyle.md) — The background style in the current context.
- [`SelectionShapeStyle`](selectionshapestyle.md) — A style used to visually indicate selection following platform conventional colors and behaviors.
- [`SeparatorShapeStyle`](separatorshapestyle.md) — A style appropriate for foreground separator or border lines.
- [`TintShapeStyle`](tintshapestyle.md) — A style that reflects the current tint color.
- [`FillShapeStyle`](fillshapestyle.md) — A shape style that displays one of the overlay fills.
- [`LinkShapeStyle`](linkshapestyle.md) — A style appropriate for links.
- [`PlaceholderTextShapeStyle`](placeholdertextshapestyle.md) — A style appropriate for placeholder text.
