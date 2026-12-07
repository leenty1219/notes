---
title: "GlassEffectTransition"
path: /documentation/swiftui/glasseffecttransition
url: https://developer.apple.com/documentation/swiftui/glasseffecttransition
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, watchOS 26.0+"
---

# GlassEffectTransition

*Structure*

A structure that describes changes to apply when a glass effect is added or removed from the view hierarchy.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, watchOS 26.0+

```swift
struct GlassEffectTransition
```

## Mentioned in

- [Applying Liquid Glass to custom views](applying-liquid-glass-to-custom-views.md)

## Topics

### Type Properties

- [`identity`](glasseffecttransition/identity.md) — The identity transition specifying no changes.
- [`matchedGeometry`](glasseffecttransition/matchedgeometry.md) — Returns the matched geometry glass effect transition.
- [`materialize`](glasseffecttransition/materialize.md) — The materialize glass effect transition which will fade in content and animate in or out the glass material but will not attempt to match the geometry of any other glass effects.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Styling views with Liquid Glass

- [Applying Liquid Glass to custom views](applying-liquid-glass-to-custom-views.md) — Configure, combine, and morph views using Liquid Glass effects.
- [Landmarks: Building an app with Liquid Glass](landmarks-building-an-app-with-liquid-glass.md) — Enhance your app experience with system-provided and custom Liquid Glass.
- [`glassEffect(_:in:)`](view/glasseffect(__in_)~831f48.md) — Applies the Liquid Glass effect to a view.
- [`glassEffectID(_:in:)`](view/glasseffectid(__in_)~0f8d69.md) — Associates an identity value to Liquid Glass effects defined within this view.
- [`glassEffectTransition(_:)`](view/glasseffecttransition(__)~c40a9d.md) — Associates a glass effect transition with any glass effects defined within this view.
- [`glassEffectUnion(id:namespace:)`](view/glasseffectunion(id_namespace_)~8881cb.md) — Associates any Liquid Glass effects defined within this view to a union with the provided identifier.
- [`interactive(_:)`](glass/interactive(__)~9a17ad.md) — Returns a copy of the structure configured to be interactive.
- [`GlassEffectContainer`](glasseffectcontainer.md) — A view that combines multiple Liquid Glass shapes into a single shape that can morph individual shapes into one another.
- [`GlassButtonStyle`](glassbuttonstyle.md) — A button style that applies glass border artwork based on the button’s context.
- [`GlassProminentButtonStyle`](glassprominentbuttonstyle.md) — A button style that applies prominent glass border artwork based on the button’s context.
- [`DefaultGlassEffectShape`](defaultglasseffectshape.md) — The default shape applied by glass effects, a capsule.
