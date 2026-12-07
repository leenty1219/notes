---
title: "AngularGradient"
path: /documentation/swiftui/angulargradient
url: https://developer.apple.com/documentation/swiftui/angulargradient
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AngularGradient

*Structure*

An angular gradient.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct AngularGradient
```

## Overview

An angular gradient is also known as a “conic” gradient. This gradient applies the color function as the angle changes, relative to a center point and defined start and end angles. If `endAngle - startAngle > 2π`, the gradient only draws the last complete turn. If `endAngle - startAngle < 2π`, the gradient fills the missing area with the colors defined by gradient locations one and zero, transitioning between the two halfway across the missing area. The gradient maps the unit space center point into the bounding rectangle of each shape filled with the gradient.

When using an angular gradient as a shape style, you can also use [`angularGradient(_:center:startAngle:endAngle:)`](shapestyle/angulargradient(__center_startangle_endangle_)~a245cd.md), [`conicGradient(_:center:angle:)`](shapestyle/conicgradient(__center_angle_)~9bc70c.md), or similar methods.

## Topics

### Creating a full rotation angular gradient

- [`init(gradient:center:angle:)`](angulargradient/init(gradient_center_angle_)~1b52d9.md) — Creates a conic gradient that completes a full turn.
- [`init(colors:center:angle:)`](angulargradient/init(colors_center_angle_)~0db18a.md) — Creates a conic gradient from a collection of colors that completes a full turn.
- [`init(stops:center:angle:)`](angulargradient/init(stops_center_angle_)~424ad8.md) — Creates a conic gradient from a collection of color stops that completes a full turn.

### Creating a partial rotation angular gradient

- [`init(gradient:center:startAngle:endAngle:)`](angulargradient/init(gradient_center_startangle_endangle_)~17af38.md) — Creates an angular gradient.
- [`init(colors:center:startAngle:endAngle:)`](angulargradient/init(colors_center_startangle_endangle_)~f5cb47.md) — Creates an angular gradient from a collection of colors.
- [`init(stops:center:startAngle:endAngle:)`](angulargradient/init(stops_center_startangle_endangle_)~f18c82.md) — Creates an angular gradient from a collection of color stops.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`ShapeStyle`](shapestyle.md) — A color or pattern to use when rendering a shape.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Supporting types

- [`EllipticalGradient`](ellipticalgradient.md) — A radial gradient that draws an ellipse.
- [`LinearGradient`](lineargradient.md) — A linear gradient.
- [`RadialGradient`](radialgradient.md) — A radial gradient.
- [`Material`](material.md) — A background material type.
- [`ImagePaint`](imagepaint.md) — A shape style that fills a shape by repeating a region of an image.
- [`HierarchicalShapeStyle`](hierarchicalshapestyle.md) — A shape style that maps to one of the numbered content styles.
- [`HierarchicalShapeStyleModifier`](hierarchicalshapestylemodifier.md) — Styles that you can apply to hierarchical shapes.
- [`ForegroundStyle`](foregroundstyle.md) — The foreground style in the current context.
- [`BackgroundStyle`](backgroundstyle.md) — The background style in the current context.
- [`SelectionShapeStyle`](selectionshapestyle.md) — A style used to visually indicate selection following platform conventional colors and behaviors.
- [`SeparatorShapeStyle`](separatorshapestyle.md) — A style appropriate for foreground separator or border lines.
- [`TintShapeStyle`](tintshapestyle.md) — A style that reflects the current tint color.
- [`FillShapeStyle`](fillshapestyle.md) — A shape style that displays one of the overlay fills.
- [`LinkShapeStyle`](linkshapestyle.md) — A style appropriate for links.
- [`PlaceholderTextShapeStyle`](placeholdertextshapestyle.md) — A style appropriate for placeholder text.
