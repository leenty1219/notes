---
title: "GlassBackgroundEffect"
path: /documentation/swiftui/glassbackgroundeffect
url: https://developer.apple.com/documentation/swiftui/glassbackgroundeffect
kind: protocol
module: SwiftUI
platforms: "visionOS 2.4+"
---

# GlassBackgroundEffect

*Protocol*

A specification for the appearance of a glass background.

**Availability:** visionOS 2.4+

```swift
protocol GlassBackgroundEffect
```

## Topics

### Associated Types

- [`Body`](glassbackgroundeffect/body.md) — The type of effect representing the body of this effect. When you create a custom effect, Swift infers this type from your implementation of the required [`makeBody(configuration:)`](glassbackgroundeffect/makebody(configuration_)~f7928d....

### Instance Methods

- [`makeBody(configuration:)`](glassbackgroundeffect/makebody(configuration_)~f7928d.md) — Defines the effect produced by this effect.

### Type Aliases

- [`GlassBackgroundEffect.Configuration`](glassbackgroundeffect/configuration.md) — The configuration type passed to `makeBody(configuration:)`.

### Type Properties

- [`automatic`](glassbackgroundeffect/automatic.md) — The default glass background effect, based on the glass’s context.
- [`feathered`](glassbackgroundeffect/feathered.md) — A feathered background effect with default padding amount and default soft edge radial size.
- [`plate`](glassbackgroundeffect/plate.md) — A plate glass background effect.

### Type Methods

- [`feathered(padding:softEdgeRadius:)`](glassbackgroundeffect/feathered(padding_softedgeradius_)~7e0029.md) — A feathered background effect with custom padding and soft edge radius.

## Relationships

### Conforming Types

- [`AutomaticGlassBackgroundEffect`](automaticglassbackgroundeffect.md) — The automatic glass background effect.
- [`FeatheredGlassBackgroundEffect`](featheredglassbackgroundeffect.md) — The feathered glass background effect.
- [`PlateGlassBackgroundEffect`](plateglassbackgroundeffect.md) — The plate glass background effect.

## See Also

### Adding a glass background on views in visionOS

- [`glassBackgroundEffect(displayMode:)`](view/glassbackgroundeffect(displaymode_)~db5b01.md) — Fills the view’s background with an automatic glass background effect and container-relative rounded rectangle shape.
- [`glassBackgroundEffect(in:displayMode:)`](view/glassbackgroundeffect(in_displaymode_)~9753ff.md) — Fills the view’s background with an automatic glass background effect and a shape that you specify.
- [`GlassBackgroundDisplayMode`](glassbackgrounddisplaymode.md) — The display mode of a glass background.
- [`AutomaticGlassBackgroundEffect`](automaticglassbackgroundeffect.md) — The automatic glass background effect.
- [`GlassBackgroundEffectConfiguration`](glassbackgroundeffectconfiguration.md) — A configuration used to build a custom effect.
- [`FeatheredGlassBackgroundEffect`](featheredglassbackgroundeffect.md) — The feathered glass background effect.
- [`PlateGlassBackgroundEffect`](plateglassbackgroundeffect.md) — The plate glass background effect.
