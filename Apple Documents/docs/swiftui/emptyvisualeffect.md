---
title: "EmptyVisualEffect"
path: /documentation/swiftui/emptyvisualeffect
url: https://developer.apple.com/documentation/swiftui/emptyvisualeffect
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# EmptyVisualEffect

*Structure*

The base visual effect that you apply additional effect to.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct EmptyVisualEffect
```

## Overview

`EmptyVisualEffect` does not change the appearance of the view that it is applied to.

## Topics

### Creating an empty visual effect

- [`init()`](emptyvisualeffect/init().md) — Creates a new empty visual effect.

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`VisualEffect`](visualeffect.md) — Visual Effects change the visual appearance of a view without changing its ancestors or descendents.

## See Also

### Applying effects based on geometry

- [`visualEffect(_:)`](view/visualeffect(__)~f46d46.md) — Applies effects to this view, while providing access to layout information through a geometry proxy.
- [`visualEffect3D(_:)`](view/visualeffect3d(__)~397ac6.md) — Applies effects to this view, while providing access to layout information through a 3D geometry proxy.
- [`VisualEffect`](visualeffect.md) — Visual Effects change the visual appearance of a view without changing its ancestors or descendents.
