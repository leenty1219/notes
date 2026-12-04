---
title: "FeatheredGlassBackgroundEffect"
path: /documentation/swiftui/featheredglassbackgroundeffect
url: https://developer.apple.com/documentation/swiftui/featheredglassbackgroundeffect
kind: struct
module: SwiftUI
platforms: "visionOS 2.4+"
---

# FeatheredGlassBackgroundEffect

*Structure*

The feathered glass background effect.

**Availability:** visionOS 2.4+

```swift
struct FeatheredGlassBackgroundEffect
```

## Overview

You can also use [`feathered`](glassbackgroundeffect/feathered.md) to construct this effect.

The layout size of a view with feathered glass background is based on the content size instead of the glass background size. When the glass background is clipped by an outer container, such as VStack or HStack, it can be resolved by increasing content size, such as content padding, or reducing the feathered glass background size with its padding parameter.

## Topics

### Initializers

- [`init()`](featheredglassbackgroundeffect/init().md) — Creates a feathered glass background effect.
- [`init(padding:softEdgeRadius:)`](featheredglassbackgroundeffect/init(padding_softedgeradius_)~ce854c.md) — Creates a feathered glassBackground effect.

## Relationships

### Conforms To

- [`GlassBackgroundEffect`](glassbackgroundeffect.md) — A specification for the appearance of a glass background.

## See Also

### Adding a glass background on views in visionOS

- [`glassBackgroundEffect(displayMode:)`](view/glassbackgroundeffect(displaymode_)~db5b01.md) — Fills the view’s background with an automatic glass background effect and container-relative rounded rectangle shape.
- [`glassBackgroundEffect(in:displayMode:)`](view/glassbackgroundeffect(in_displaymode_)~9753ff.md) — Fills the view’s background with an automatic glass background effect and a shape that you specify.
- [`GlassBackgroundDisplayMode`](glassbackgrounddisplaymode.md) — The display mode of a glass background.
- [`GlassBackgroundEffect`](glassbackgroundeffect.md) — A specification for the appearance of a glass background.
- [`AutomaticGlassBackgroundEffect`](automaticglassbackgroundeffect.md) — The automatic glass background effect.
- [`GlassBackgroundEffectConfiguration`](glassbackgroundeffectconfiguration.md) — A configuration used to build a custom effect.
- [`PlateGlassBackgroundEffect`](plateglassbackgroundeffect.md) — The plate glass background effect.
