---
title: "AnyCompositorContent"
path: /documentation/swiftui/anycompositorcontent
url: https://developer.apple.com/documentation/swiftui/anycompositorcontent
kind: struct
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# AnyCompositorContent

*Structure*

Type erased compositor content.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
nonisolated struct AnyCompositorContent
```

## Topics

### Initializers

- [`init(_:)`](anycompositorcontent/init(__)~00a2b9.md) — Create an instance that type-erases `CompositorContent`.
- [`init(erasing:)`](anycompositorcontent/init(erasing_)~b8d4b1.md)

## Relationships

### Conforms To

- [`CompositorContent`](compositorcontent.md) — A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.

## See Also

### Compositing views

- [`blendMode(_:)`](view/blendmode(__)~e25639.md) — Sets the blend mode for compositing this view with overlapping views.
- [`compositingGroup()`](view/compositinggroup().md) — Wraps this view in a compositing group.
- [`drawingGroup(opaque:colorMode:)`](view/drawinggroup(opaque_colormode_)~7cbc81.md) — Composites this view’s contents into an offscreen image before final display.
- [`BlendMode`](blendmode.md) — Modes for compositing a view with overlapping content.
- [`ColorRenderingMode`](colorrenderingmode.md) — The set of possible working color spaces for color-compositing operations.
- [`CompositorContent`](compositorcontent.md) — A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.
- [`CompositorContentBuilder`](compositorcontentbuilder.md) — A result builder for composing a collection of [`CompositorContent`](compositorcontent.md) elements.
