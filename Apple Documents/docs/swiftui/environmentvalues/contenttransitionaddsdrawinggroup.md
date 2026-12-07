---
title: "contentTransitionAddsDrawingGroup"
path: /documentation/swiftui/environmentvalues/contenttransitionaddsdrawinggroup
url: https://developer.apple.com/documentation/swiftui/environmentvalues/contenttransitionaddsdrawinggroup
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# contentTransitionAddsDrawingGroup

*Instance Property*

A Boolean value that controls whether views that render content transitions use GPU-accelerated rendering.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var contentTransitionAddsDrawingGroup: Bool { get set }
```

## Discussion

Setting this value to `true` causes SwiftUI to wrap content transitions with a [`drawingGroup(opaque:colorMode:)`](../view/drawinggroup(opaque_colormode_)~7cbc81.md) modifier.

## See Also

### Defining transitions

- [`transition(_:)`](../view/transition(__)~143fb8.md) — Associates a transition with the view.
- [`Transition`](../transition.md) — A description of view changes to apply when a view is added to and removed from the view hierarchy.
- [`TransitionProperties`](../transitionproperties.md) — The properties a `Transition` can have.
- [`TransitionPhase`](../transitionphase.md) — An indication of which the current stage of a transition.
- [`AsymmetricTransition`](../asymmetrictransition.md) — A composite `Transition` that uses a different transition for insertion versus removal.
- [`AnyTransition`](../anytransition.md) — A type-erased transition.
- [`contentTransition(_:)`](../view/contenttransition(__)~7b49ea.md) — Modifies the view to use a given transition as its method of animating changes to the contents of its views.
- [`contentTransition`](contenttransition.md) — The current method of animating the contents of views.
- [`ContentTransition`](../contenttransition.md) — A kind of transition that applies to the content within a single view, rather than to the insertion or removal of a view.
- [`PlaceholderContentView`](../placeholdercontentview.md) — A placeholder used to construct an inline modifier, transition, or other helper type.
