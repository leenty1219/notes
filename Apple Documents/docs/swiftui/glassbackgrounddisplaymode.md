---
title: "GlassBackgroundDisplayMode"
path: /documentation/swiftui/glassbackgrounddisplaymode
url: https://developer.apple.com/documentation/swiftui/glassbackgrounddisplaymode
kind: enum
module: SwiftUI
platforms: "visionOS 1.0+"
---

# GlassBackgroundDisplayMode

*Enumeration*

The display mode of a glass background.

**Availability:** visionOS 1.0+

```swift
enum GlassBackgroundDisplayMode
```

## Overview

Use a value of this type to indicate when to display a glass background that you add to a view using a view modifier like [`glassBackgroundEffect(displayMode:)`](view/glassbackgroundeffect(displaymode_)~db5b01.md).

## Topics

### Getting the mode

- [`GlassBackgroundDisplayMode.always`](glassbackgrounddisplaymode/always.md) — Always display the glass material.
- [`GlassBackgroundDisplayMode.implicit`](glassbackgrounddisplaymode/implicit.md) — Display the glass material only when the view isn’t already contained in glass.
- [`GlassBackgroundDisplayMode.never`](glassbackgrounddisplaymode/never.md) — Never display the glass material.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding a glass background on views in visionOS

- [`glassBackgroundEffect(displayMode:)`](view/glassbackgroundeffect(displaymode_)~db5b01.md) — Fills the view’s background with an automatic glass background effect and container-relative rounded rectangle shape.
- [`glassBackgroundEffect(in:displayMode:)`](view/glassbackgroundeffect(in_displaymode_)~9753ff.md) — Fills the view’s background with an automatic glass background effect and a shape that you specify.
- [`GlassBackgroundEffect`](glassbackgroundeffect.md) — A specification for the appearance of a glass background.
- [`AutomaticGlassBackgroundEffect`](automaticglassbackgroundeffect.md) — The automatic glass background effect.
- [`GlassBackgroundEffectConfiguration`](glassbackgroundeffectconfiguration.md) — A configuration used to build a custom effect.
- [`FeatheredGlassBackgroundEffect`](featheredglassbackgroundeffect.md) — The feathered glass background effect.
- [`PlateGlassBackgroundEffect`](plateglassbackgroundeffect.md) — The plate glass background effect.
