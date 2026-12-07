---
title: "EmptyHoverEffectContent"
path: /documentation/swiftui/emptyhovereffectcontent
url: https://developer.apple.com/documentation/swiftui/emptyhovereffectcontent
kind: struct
module: SwiftUI
platforms: "visionOS 2.0+"
---

# EmptyHoverEffectContent

*Structure*

An empty base effect that you use to build other effects.

**Availability:** visionOS 2.0+

```swift
struct EmptyHoverEffectContent
```

## Relationships

### Conforms To

- [`HoverEffectContent`](hovereffectcontent.md) — A type that describes the effects of a view for a particular hover effect phase.

## See Also

### Changing view appearance for hover events

- [`hoverEffect(_:)`](view/hovereffect(__)~5ae7fc.md) — Applies a hover effect to this view.
- [`HoverEffect`](hovereffect.md) — An effect applied when the pointer hovers over a view.
- [`hoverEffect(_:in:isEnabled:)`](view/hovereffect(__in_isenabled_)~6aebb0.md) — Applies a hover effect to this view, optionally adding it to a [`HoverEffectGroup`](hovereffectgroup.md).
- [`hoverEffect(in:isEnabled:body:)`](view/hovereffect(in_isenabled_body_)~697fd8.md) — Applies a hover effect to this view described by the given closure.
- [`CustomHoverEffect`](customhovereffect.md) — A type that represents how a view should change when a pointer hovers over a view, or when someone looks at the view.
- [`ContentHoverEffect`](contenthovereffect.md) — A `CustomHoverEffect` that applies effects to a view on hover using a closure.
- [`HoverEffectGroup`](hovereffectgroup.md) — Describes a grouping of effects that activate together.
- [`hoverEffectGroup()`](view/hovereffectgroup().md) — Adds an implicit [`HoverEffectGroup`](hovereffectgroup.md) to all effects defined on descendant views, so that all effects added to subviews activate as a group whenever this view or any descendant views are hovered.
- [`hoverEffectGroup(_:)`](view/hovereffectgroup(__)~5dc72f.md) — Adds a [`HoverEffectGroup`](hovereffectgroup.md) to all effects defined on descendant views, and activates the group whenever this view or any descendant views are hovered.
- [`hoverEffectGroup(id:in:behavior:)`](view/hovereffectgroup(id_in_behavior_)~58ffc6.md) — Adds a [`HoverEffectGroup`](hovereffectgroup.md) to all effects defined on descendant views, and activates the group whenever this view or any descendant views are hovered.
- [`GroupHoverEffect`](grouphovereffect.md) — A `CustomHoverEffect` that activates a named group of effects.
- [`HoverEffectContent`](hovereffectcontent.md) — A type that describes the effects of a view for a particular hover effect phase.
- [`handPointerBehavior(_:)`](view/handpointerbehavior(__)~e5dff4.md) — Sets the behavior of the hand pointer while the user is interacting with the view.
- [`HandPointerBehavior`](handpointerbehavior.md) — A behavior that can be applied to the hand pointer while the user is interacting with a view.
