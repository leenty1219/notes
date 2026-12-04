---
title: "BlendMode"
path: /documentation/swiftui/blendmode
url: https://developer.apple.com/documentation/swiftui/blendmode
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# BlendMode

*Enumeration*

Modes for compositing a view with overlapping content.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum BlendMode
```

## Topics

### Getting the default

- [`BlendMode.normal`](blendmode/normal.md)

### Darkening

- [`BlendMode.darken`](blendmode/darken.md)
- [`BlendMode.multiply`](blendmode/multiply.md)
- [`BlendMode.colorBurn`](blendmode/colorburn.md)
- [`BlendMode.plusDarker`](blendmode/plusdarker.md)

### Lightening

- [`BlendMode.lighten`](blendmode/lighten.md)
- [`BlendMode.screen`](blendmode/screen.md)
- [`BlendMode.colorDodge`](blendmode/colordodge.md)
- [`BlendMode.plusLighter`](blendmode/pluslighter.md)

### Adding contrast

- [`BlendMode.overlay`](blendmode/overlay.md)
- [`BlendMode.softLight`](blendmode/softlight.md)
- [`BlendMode.hardLight`](blendmode/hardlight.md)

### Inverting

- [`BlendMode.difference`](blendmode/difference.md)
- [`BlendMode.exclusion`](blendmode/exclusion.md)

### Mixing color components

- [`BlendMode.hue`](blendmode/hue.md)
- [`BlendMode.saturation`](blendmode/saturation.md)
- [`BlendMode.color`](blendmode/color.md)
- [`BlendMode.luminosity`](blendmode/luminosity.md)

### Accessing Porter-Duff modes

- [`BlendMode.sourceAtop`](blendmode/sourceatop.md)
- [`BlendMode.destinationOver`](blendmode/destinationover.md)
- [`BlendMode.destinationOut`](blendmode/destinationout.md)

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
- [`ColorRenderingMode`](colorrenderingmode.md) — The set of possible working color spaces for color-compositing operations.
- [`CompositorContent`](compositorcontent.md) — A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.
- [`CompositorContentBuilder`](compositorcontentbuilder.md) — A result builder for composing a collection of [`CompositorContent`](compositorcontent.md) elements.
- [`AnyCompositorContent`](anycompositorcontent.md) — Type erased compositor content.
