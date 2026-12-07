---
title: "GeometryEffect"
path: /documentation/swiftui/geometryeffect
url: https://developer.apple.com/documentation/swiftui/geometryeffect
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# GeometryEffect

*Protocol*

An effect that changes the visual appearance of a view, largely without changing its ancestors or descendants.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated protocol GeometryEffect : Animatable, ViewModifier where Self.Body == Never
```

## Overview

The only change the effect makes to the view’s ancestors and descendants is to change the coordinate transform to and from them.

## Topics

### Applying effects

- [`effectValue(size:)`](geometryeffect/effectvalue(size_)~af9691.md) — Returns the current value of the effect.
- [`ignoredByLayout()`](geometryeffect/ignoredbylayout().md) — Returns an effect that produces the same geometry transform as this effect, but only applies the transform while rendering its view.

## Relationships

### Inherits From

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`ViewModifier`](viewmodifier.md) — A modifier that you apply to a view or another view modifier, producing a different version of the original value.

## See Also

### Synchronizing geometries

- [`matchedGeometryEffect(id:in:properties:anchor:isSource:)`](view/matchedgeometryeffect(id_in_properties_anchor_issource_)~c468fb.md) — Defines a group of views with synchronized geometry using an identifier and namespace that you provide.
- [`MatchedGeometryProperties`](matchedgeometryproperties.md) — A set of view properties that may be synchronized between views using the `View.matchedGeometryEffect()` function.
- [`Namespace`](namespace.md) — A dynamic property type that allows access to a namespace defined by the persistent identity of the object containing the property (e.g. a view).
- [`geometryGroup()`](view/geometrygroup().md) — Isolates the geometry (e.g. position and size) of the view from its parent view.
