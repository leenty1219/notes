---
title: "isHoverEffectEnabled"
path: /documentation/swiftui/environmentvalues/ishovereffectenabled
url: https://developer.apple.com/documentation/swiftui/environmentvalues/ishovereffectenabled
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+"
---

# isHoverEffectEnabled

*Instance Property*

A Boolean value that indicates whether the view associated with this environment allows hover effects to be displayed.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+

```swift
var isHoverEffectEnabled: Bool { get set }
```

## Discussion

The default value is `true`.

## See Also

### Responding to hover events

- [`onHover(perform:)`](../view/onhover(perform_)~21862d.md) — Adds an action to perform when the user moves the pointer over or away from the view’s frame.
- [`hoverEffect(_:isEnabled:)`](../view/hovereffect(__isenabled_)~a69329.md) — Applies a hover effect to this view.
- [`hoverEffectDisabled(_:)`](../view/hovereffectdisabled(__)~a85ed3.md) — Adds a condition that controls whether this view can display hover effects.
- [`defaultHoverEffect(_:)`](../view/defaulthovereffect(__)~b99167.md) — Sets the default hover effect to use for views within this view.
- [`HoverPhase`](../hoverphase.md) — The current hovering state and value of the pointer.
- [`HoverEffectPhaseOverride`](../hovereffectphaseoverride.md) — Options for overriding a hover effect’s current phase.
- [`OrnamentHoverContentEffect`](../ornamenthovercontenteffect.md) — Presents an ornament on hover using a custom effect.
- [`OrnamentHoverEffect`](../ornamenthovereffect.md) — Presents an ornament on hover.
- [`onContinuousHover(coordinateSpace:perform:)`](../view/oncontinuoushover(coordinatespace_perform_)~3d36b5.md) — Adds an action to perform when the pointer enters, moves within, and exits the view’s bounds.
