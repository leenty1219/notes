---
title: "ButtonBorderShape"
path: /documentation/swiftui/buttonbordershape
url: https://developer.apple.com/documentation/swiftui/buttonbordershape
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ButtonBorderShape

*Structure*

A shape used to draw a button’s border.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ButtonBorderShape
```

## Overview

Use the [`buttonBorderShape(_:)`](view/buttonbordershape(__)~afeaba.md) view modifier to apply the shape to bordered buttons within a view hierarchy.

## Topics

### Getting border shapes

- [`automatic`](buttonbordershape/automatic.md) — A shape that defers to the system to determine an appropriate shape for the given context and platform.
- [`capsule`](buttonbordershape/capsule.md) — A capsule shape.
- [`circle`](buttonbordershape/circle.md) — A circular shape.
- [`roundedRectangle`](buttonbordershape/roundedrectangle.md) — A rounded rectangle shape.
- [`roundedRectangle(radius:)`](buttonbordershape/roundedrectangle(radius_)~6881f2.md) — A rounded rectangle shape.

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InsettableShape`](insettableshape.md) — A shape type that is able to inset itself to produce another shape.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Creating buttons

- [`Button`](button.md) — A control that initiates an action.
- [`buttonStyle(_:)`](view/buttonstyle(__)~f53291.md) — Sets the style for buttons within this view to a button style with a custom appearance and standard interaction behavior.
- [`buttonBorderShape(_:)`](view/buttonbordershape(__)~afeaba.md) — Sets the border shape for buttons in this view.
- [`buttonRepeatBehavior(_:)`](view/buttonrepeatbehavior(__)~7d9060.md) — Sets whether buttons in this view should repeatedly trigger their actions on prolonged interactions.
- [`ButtonRepeatBehavior`](buttonrepeatbehavior.md) — The options for controlling the repeatability of button actions.
- [`buttonRepeatBehavior`](environmentvalues/buttonrepeatbehavior.md) — Whether buttons with this associated environment should repeatedly trigger their actions on prolonged interactions.
- [`buttonSizing(_:)`](view/buttonsizing(__)~33baa6.md) — The preferred sizing behavior of buttons in the view hierarchy.
- [`ButtonSizing`](buttonsizing.md) — The sizing behavior of `Button`s and other button-like controls.
- [`ButtonRole`](buttonrole.md) — A value that describes the purpose of a button.
