---
title: "EmptyModifier"
path: /documentation/swiftui/emptymodifier
url: https://developer.apple.com/documentation/swiftui/emptymodifier
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EmptyModifier

*Structure*

An empty, or identity, modifier, used during development to switch modifiers at compile time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct EmptyModifier
```

## Overview

Use the empty modifier to switch modifiers at compile time during development. In the example below, in a debug build the [`Text`](text.md) view inside `ContentView` has a yellow background and a red border. A non-debug build reflects the default system, or container supplied appearance.

```swift
struct EmphasizedLayout: ViewModifier {
    func body(content: Content) -> some View {
        content
            .background(Color.yellow)
            .border(Color.red)
    }
}

struct ContentView: View {
    var body: some View {
        Text("Hello, World!")
            .modifier(modifier)
    }

    var modifier: some ViewModifier {
        #if DEBUG
            return EmphasizedLayout()
        #else
            return EmptyModifier()
        #endif
    }
}
```

## Topics

### Creating an empty modifier

- [`init()`](emptymodifier/init().md)

### Getting the identity modifier

- [`identity`](emptymodifier/identity.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`ViewModifier`](viewmodifier.md) — A modifier that you apply to a view or another view modifier, producing a different version of the original value.

## See Also

### Modifying a view

- [Configuring views](configuring-views.md) — Adjust the characteristics of a view by applying view modifiers.
- [Reducing view modifier maintenance](reducing-view-modifier-maintenance.md) — Bundle view modifiers that you regularly reuse into a custom view modifier.
- [`modifier(_:)`](view/modifier(__)~0478fe.md) — Applies a modifier to a view and returns a new view.
- [`ViewModifier`](viewmodifier.md) — A modifier that you apply to a view or another view modifier, producing a different version of the original value.
- [`ModifiedContent`](modifiedcontent.md) — A value with a modifier applied to it.
- [`EnvironmentalModifier`](environmentalmodifier.md) — A modifier that must resolve to a concrete modifier in an environment before use.
- [`ManipulableModifier`](manipulablemodifier.md) — A view modifier that lets hand gestures move, rotate, and scale a view.
- [`ManipulableResponderModifier`](manipulablerespondermodifier.md) — A view modifier that makes a view respond to manipulation hand gestures.
- [`ManipulableTransformBindingModifier`](manipulabletransformbindingmodifier.md) — A view modifier that applies a 3D affine transform to a view and lets hand gestures change it.
- [`ManipulationGeometryModifier`](manipulationgeometrymodifier.md) — A view modifier that tracks the geometry a manipulation gesture acts on.
- [`ManipulationGestureModifier`](manipulationgesturemodifier.md) — A view modifier that recognizes manipulation hand gestures and reports their state through a binding.
- [`ManipulationUsingGestureStateModifier`](manipulationusinggesturestatemodifier.md) — A view modifier that applies the manipulation state from a gesture on another view.
- [`Manipulable`](manipulable.md) — A namespace for various manipulable related types.
