---
title: "FillShapeView"
path: /documentation/swiftui/fillshapeview
url: https://developer.apple.com/documentation/swiftui/fillshapeview
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# FillShapeView

*Structure*

A shape provider that fills its shape.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@frozen nonisolated struct FillShapeView<Content, Style, Background> where Content : Shape, Style : ShapeStyle, Background : View
```

## Overview

You do not create this type directly, it is the return type of `Shape.fill`.

## Topics

### Creating a stroke shape view

- [`init(shape:style:fillStyle:background:)`](fillshapeview/init(shape_style_fillstyle_background_)~b72f09.md) — Create a FillShapeView.

### Getting shape view properties

- [`background`](fillshapeview/background.md) — The background shown beneath this view.
- [`fillStyle`](fillshapeview/fillstyle.md) — The fill style used when filling this view’s shape.
- [`shape`](fillshapeview/shape.md) — The shape that this type draws and provides for other drawing operations.
- [`style`](fillshapeview/style.md) — The style that fills this view’s shape.

## Relationships

### Conforms To

- [`ShapeView`](shapeview.md) — A view that provides a shape that you can use for drawing operations.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Defining shape behavior

- [`ShapeView`](shapeview.md) — A view that provides a shape that you can use for drawing operations.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`AnyShape`](anyshape.md) — A type-erased shape value.
- [`ShapeRole`](shaperole.md) — Ways of styling a shape.
- [`StrokeStyle`](strokestyle.md) — The characteristics of a stroke that traces a path.
- [`StrokeShapeView`](strokeshapeview.md) — A shape provider that strokes its shape.
- [`StrokeBorderShapeView`](strokebordershapeview.md) — A shape provider that strokes the border of its shape.
- [`FillStyle`](fillstyle.md) — A style for rasterizing vector shapes.
