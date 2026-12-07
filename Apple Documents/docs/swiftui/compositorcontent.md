---
title: "CompositorContent"
path: /documentation/swiftui/compositorcontent
url: https://developer.apple.com/documentation/swiftui/compositorcontent
kind: protocol
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# CompositorContent

*Protocol*

A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
@MainActor protocol CompositorContent
```

## Overview

Conform to this protocol when you draw an immersive scene with your own Metal renderer. Implement [`body`](compositorcontent/body-swift.property.md) to describe the content, then pass the type to an [`ImmersiveSpace`](immersivespace.md) in place of a view. The `CompositorLayer` type in CompositorServices gives you the render loop to draw into.

The following example wraps a renderer in a type that an immersive space can present:

```swift
struct StarField: CompositorContent {
    var body: some CompositorContent {
        CompositorLayer(configuration: StarFieldConfiguration()) {
            layerRenderer in
            renderLoop(layerRenderer)
        }
    }
}

@main
struct StarFieldApp: App {
    var body: some Scene {
        ImmersiveSpace {
            StarField()
        }
    }
}
```

Compose these types the same way you compose views: a body can contain another [`CompositorContent`](compositorcontent.md), and [`AnyCompositorContent`](anycompositorcontent.md) erases the concrete type when you need to return one of several kinds.

## Topics

### Associated Types

- [`Body`](compositorcontent/body-swift.associatedtype.md)

### Instance Properties

- [`body`](compositorcontent/body-swift.property.md)

### Instance Methods

- [`contentCaptureProtected(_:)`](compositorcontent/contentcaptureprotected(__)~589070.md) — Marks the view as a view that activates content protection during scene capture events, such as screenshots, screen recordings, screensharing, etc.
- [`onAppear(perform:)`](compositorcontent/onappear(perform_)~89f0c9.md) — Adds an action to perform before this content appears.
- [`onChange(of:initial:_:)`](compositorcontent/onchange(of_initial___)~0ce754.md)
- [`onDisappear(perform:)`](compositorcontent/ondisappear(perform_)~489ccd.md) — Adds an action to perform after this content disappears.
- [`onImmersionChange(initial:_:)`](compositorcontent/onimmersionchange(initial___)~406576.md) — Performs an action when the immersion state of your app changes.
- [`onWorldRecenter(action:)`](compositorcontent/onworldrecenter(action_)~c0c07c.md) — Adds an action to perform when recentering the view with the digital crown.
- [`persistentSystemOverlays(_:)`](compositorcontent/persistentsystemoverlays(__)~8dc02c.md) — Sets the preferred visibility of the non-transient system views overlaying the app.
- [`preferredSurroundingsEffect(_:)`](compositorcontent/preferredsurroundingseffect(__)~57a9a1.md) — Applies an effect to passthrough video.
- [`upperLimbVisibility(_:)`](compositorcontent/upperlimbvisibility(__)~18f6c1.md) — Sets the preferred visibility of the user’s upper limbs, while an [`ImmersiveSpace`](immersivespace.md) scene is presented.

## Relationships

### Conforming Types

- [`AnyCompositorContent`](anycompositorcontent.md) — Type erased compositor content.
- [`CompositorContentBuilder.Content`](compositorcontentbuilder/content.md) — A representation of the content of a compositor content builder.

## See Also

### Compositing views

- [`blendMode(_:)`](view/blendmode(__)~e25639.md) — Sets the blend mode for compositing this view with overlapping views.
- [`compositingGroup()`](view/compositinggroup().md) — Wraps this view in a compositing group.
- [`drawingGroup(opaque:colorMode:)`](view/drawinggroup(opaque_colormode_)~7cbc81.md) — Composites this view’s contents into an offscreen image before final display.
- [`BlendMode`](blendmode.md) — Modes for compositing a view with overlapping content.
- [`ColorRenderingMode`](colorrenderingmode.md) — The set of possible working color spaces for color-compositing operations.
- [`CompositorContentBuilder`](compositorcontentbuilder.md) — A result builder for composing a collection of [`CompositorContent`](compositorcontent.md) elements.
- [`AnyCompositorContent`](anycompositorcontent.md) — Type erased compositor content.
