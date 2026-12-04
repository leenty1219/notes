---
title: "Anchor.Source"
path: /documentation/swiftui/anchor/source
url: https://developer.apple.com/documentation/swiftui/anchor/source
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Anchor.Source

*Structure*

A type-erased geometry value that produces an anchored value of a given type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Source
```

## Overview

SwiftUI passes anchored geometry values around the view tree via preference keys. It then converts them back into the local coordinate space using a [`GeometryProxy`](../geometryproxy.md) value.

## Topics

### Getting point anchor sources

- [`point(_:)`](source/point(__)~cb5565.md)
- [`unitPoint(_:)`](source/unitpoint(__)~abb76c.md)

### Getting rectangle anchor sources

- [`rect(_:)`](source/rect(__)~0e6688.md) — Returns an anchor source rect defined by `r` in the current view.
- [`bounds`](source/bounds.md) — An anchor source rect defined as the entire bounding rect of the current view.

### Getting top anchor sources

- [`topLeading`](source/topleading.md)
- [`top`](source/top.md)
- [`topTrailing`](source/toptrailing.md)

### Getting middle anchor sources

- [`leading`](source/leading.md)
- [`center`](source/center-869al.md)
- [`trailing`](source/trailing.md)

### Getting bottom anchor sources

- [`bottomTrailing`](source/bottomtrailing.md)
- [`bottom`](source/bottom.md)
- [`bottomLeading`](source/bottomleading.md)

### Creating an anchor source

- [`init(_:)`](source/init(__)~00a2b9.md)

### Type Properties

- [`bounds3D`](source/bounds3d.md) — An anchor source rect defined as the entire bounding rect of the current element.
- [`center`](source/center-6w6ww.md) *(deprecated)*
- [`center3D`](source/center3d.md)

### Type Methods

- [`point3D(_:)`](source/point3d(__)~82f0ec.md)
- [`rect3D(_:)`](source/rect3d(__)~5b8cbe.md) — Returns an anchor source rect defined by `r` in the current element.
- [`unitPoint3D(_:)`](source/unitpoint3d(__)~2b30e0.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
