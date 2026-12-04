---
title: "CompositorContentBuilder"
path: /documentation/swiftui/compositorcontentbuilder
url: https://developer.apple.com/documentation/swiftui/compositorcontentbuilder
kind: struct
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# CompositorContentBuilder

*Structure*

A result builder for composing a collection of [`CompositorContent`](compositorcontent.md) elements.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
@resultBuilder struct CompositorContentBuilder
```

## Topics

### Structures

- [`CompositorContentBuilder.Content`](compositorcontentbuilder/content.md) — A representation of the content of a compositor content builder.

### Type Methods

- [`buildBlock(_:)`](compositorcontentbuilder/buildblock(__)~3ad7cd.md)
- [`buildEither(first:)`](compositorcontentbuilder/buildeither(first_)~ccb979.md) — Produces content for a conditional statement in a multi-statement closure when the condition is true.
- [`buildEither(second:)`](compositorcontentbuilder/buildeither(second_)~3dd8df.md) — Produces content for a conditional statement in a multi-statement closure when the condition is false.
- [`buildExpression(_:)`](compositorcontentbuilder/buildexpression(__)~e4634c.md)
- [`buildLimitedAvailability(_:)`](compositorcontentbuilder/buildlimitedavailability(__)~d61a01.md) — Processes scene content for a conditional compiler-control statement that performs an availability check.

## See Also

### Compositing views

- [`blendMode(_:)`](view/blendmode(__)~e25639.md) — Sets the blend mode for compositing this view with overlapping views.
- [`compositingGroup()`](view/compositinggroup().md) — Wraps this view in a compositing group.
- [`drawingGroup(opaque:colorMode:)`](view/drawinggroup(opaque_colormode_)~7cbc81.md) — Composites this view’s contents into an offscreen image before final display.
- [`BlendMode`](blendmode.md) — Modes for compositing a view with overlapping content.
- [`ColorRenderingMode`](colorrenderingmode.md) — The set of possible working color spaces for color-compositing operations.
- [`CompositorContent`](compositorcontent.md) — A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.
- [`AnyCompositorContent`](anycompositorcontent.md) — Type erased compositor content.
