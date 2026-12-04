---
title: "hoverEffect(in:isEnabled:body:)"
path: /documentation/swiftui/customhovereffect/hovereffect(in:isenabled:body:)-swift.method
url: https://developer.apple.com/documentation/swiftui/customhovereffect/hovereffect(in:isenabled:body:)-swift.method
kind: method
module: SwiftUI
platforms: "visionOS 2.0+"
---

# hoverEffect(in:isEnabled:body:)

*Instance Method*

Applies a hover effect based on the current phase.

**Availability:** visionOS 2.0+

```swift
func hoverEffect(in group: HoverEffectGroup? = nil, isEnabled: Bool = true, body: @escaping (EmptyHoverEffectContent, Bool, GeometryProxy) -> some HoverEffectContent) -> some CustomHoverEffect

```

## Parameters

- `group`: An optional [`HoverEffectGroup`](../hovereffectgroup.md) to add this effect to.
- `isEnabled`: Whether the effect is enabled or not. If `false`, the effect’s inactive state will be applied, and it will not apply the active state when hovered.
- `body`: The closure that constructs a `HoverEffectContent` for each of the effect’s phases.

## Return Value

A new effect that changes a view’s appearance when hovered.

## Discussion

You use this modifier to describe how a view should change when hovered. The given closure is provided an empty effect that you use to compose an effect, as well as a boolean describing which phase is being requested. A [`GeometryProxy`](../geometryproxy.md) is also provided, allowing effects to change based on the view’s geometry.

In the following example, the effect will apply a scale of 1.0 to a view when inactive, and then scale to 1.1 when active:

```swift
struct ScaleHoverEffect: CustomHoverEffect {
    func body(content: Content) -> some CustomHoverEffect {
        content.hoverEffect { effect, isActive, proxy in
            effect.scaleEffect(!isActive ? 1.0 : 1.1)
        }
    }
}
```

Use the [`animation(_:body:)`](../hovereffectcontent/animation(__body_)~f78c37.md) modifier to specify how visual changes should be animated.

## See Also

### Creating custom hover effects

- [`hoverEffect(_:in:isEnabled:)`](hovereffect(__in_isenabled_)~6aebb0.md) — Applies this effect in parallel with the given `effect`.
- [`hoverEffectGroup(_:)`](hovereffectgroup(__)-swift.method~dcfc98.md) — Activates this effect as part of an effect group.
- [`hoverEffectGroup(id:in:behavior:)`](hovereffectgroup(id_in_behavior_)-swift.method~581adc.md) — Activates this effect as part of an effect group.
- [`hoverEffectDisabled(_:)`](hovereffectdisabled(__)~a85ed3.md) — Disables this hover effect.
