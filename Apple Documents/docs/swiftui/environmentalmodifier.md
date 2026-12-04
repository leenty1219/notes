---
title: "EnvironmentalModifier"
path: /documentation/swiftui/environmentalmodifier
url: https://developer.apple.com/documentation/swiftui/environmentalmodifier
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EnvironmentalModifier

*Protocol*

A modifier that must resolve to a concrete modifier in an environment before use.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol EnvironmentalModifier : ViewModifier where Self.Body == Never
```

## Topics

### Resolving a modifier

- [`resolve(in:)`](environmentalmodifier/resolve(in_)~f7939e.md) — Resolve to a concrete modifier in the given `environment`.
- [`ResolvedModifier`](environmentalmodifier/resolvedmodifier.md) — The type of modifier to use after being resolved.

## Relationships

### Inherits From

- [`ViewModifier`](viewmodifier.md) — A modifier that you apply to a view or another view modifier, producing a different version of the original value.

## See Also

### Modifying a view

- [Configuring views](configuring-views.md) — Adjust the characteristics of a view by applying view modifiers.
- [Reducing view modifier maintenance](reducing-view-modifier-maintenance.md) — Bundle view modifiers that you regularly reuse into a custom view modifier.
- [`modifier(_:)`](view/modifier(__)~0478fe.md) — Applies a modifier to a view and returns a new view.
- [`ViewModifier`](viewmodifier.md) — A modifier that you apply to a view or another view modifier, producing a different version of the original value.
- [`EmptyModifier`](emptymodifier.md) — An empty, or identity, modifier, used during development to switch modifiers at compile time.
- [`ModifiedContent`](modifiedcontent.md) — A value with a modifier applied to it.
- [`ManipulableModifier`](manipulablemodifier.md) — A view modifier that lets hand gestures move, rotate, and scale a view.
- [`ManipulableResponderModifier`](manipulablerespondermodifier.md) — A view modifier that makes a view respond to manipulation hand gestures.
- [`ManipulableTransformBindingModifier`](manipulabletransformbindingmodifier.md) — A view modifier that applies a 3D affine transform to a view and lets hand gestures change it.
- [`ManipulationGeometryModifier`](manipulationgeometrymodifier.md) — A view modifier that tracks the geometry a manipulation gesture acts on.
- [`ManipulationGestureModifier`](manipulationgesturemodifier.md) — A view modifier that recognizes manipulation hand gestures and reports their state through a binding.
- [`ManipulationUsingGestureStateModifier`](manipulationusinggesturestatemodifier.md) — A view modifier that applies the manipulation state from a gesture on another view.
- [`Manipulable`](manipulable.md) — A namespace for various manipulable related types.
