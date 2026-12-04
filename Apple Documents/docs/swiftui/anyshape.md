---
title: "AnyShape"
path: /documentation/swiftui/anyshape
url: https://developer.apple.com/documentation/swiftui/anyshape
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AnyShape

*Structure*

A type-erased shape value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct AnyShape
```

## Overview

You can use this type to dynamically switch between shape types:

```swift
struct MyClippedView: View {
    var isCircular: Bool

    var body: some View {
        OtherView().clipShape(isCircular ?
            AnyShape(Circle()) : AnyShape(Capsule()))
    }
}
```

## Topics

### Creating a shape

- [`init(_:)`](anyshape/init(__)~00a2b9.md) — Create an any shape instance from a shape.

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Defining shape behavior

- [`ShapeView`](shapeview.md) — A view that provides a shape that you can use for drawing operations.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`ShapeRole`](shaperole.md) — Ways of styling a shape.
- [`StrokeStyle`](strokestyle.md) — The characteristics of a stroke that traces a path.
- [`StrokeShapeView`](strokeshapeview.md) — A shape provider that strokes its shape.
- [`StrokeBorderShapeView`](strokebordershapeview.md) — A shape provider that strokes the border of its shape.
- [`FillStyle`](fillstyle.md) — A style for rasterizing vector shapes.
- [`FillShapeView`](fillshapeview.md) — A shape provider that fills its shape.
