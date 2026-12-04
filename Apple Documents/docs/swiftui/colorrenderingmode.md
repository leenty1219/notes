---
title: "ColorRenderingMode"
path: /documentation/swiftui/colorrenderingmode
url: https://developer.apple.com/documentation/swiftui/colorrenderingmode
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ColorRenderingMode

*Enumeration*

The set of possible working color spaces for color-compositing operations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum ColorRenderingMode
```

## Overview

Each color space guarantees the preservation of a particular range of color values.

## Topics

### Getting rendering modes

- [`ColorRenderingMode.extendedLinear`](colorrenderingmode/extendedlinear.md) — The extended linear sRGB working color space.
- [`ColorRenderingMode.linear`](colorrenderingmode/linear.md) — The linear sRGB working color space.
- [`ColorRenderingMode.nonLinear`](colorrenderingmode/nonlinear.md) — The non-linear sRGB working color space.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Compositing views

- [`blendMode(_:)`](view/blendmode(__)~e25639.md) — Sets the blend mode for compositing this view with overlapping views.
- [`compositingGroup()`](view/compositinggroup().md) — Wraps this view in a compositing group.
- [`drawingGroup(opaque:colorMode:)`](view/drawinggroup(opaque_colormode_)~7cbc81.md) — Composites this view’s contents into an offscreen image before final display.
- [`BlendMode`](blendmode.md) — Modes for compositing a view with overlapping content.
- [`CompositorContent`](compositorcontent.md) — A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.
- [`CompositorContentBuilder`](compositorcontentbuilder.md) — A result builder for composing a collection of [`CompositorContent`](compositorcontent.md) elements.
- [`AnyCompositorContent`](anycompositorcontent.md) — Type erased compositor content.
