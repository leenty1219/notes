---
title: "CAEmitterLayerRenderMode"
path: /documentation/quartzcore/caemitterlayerrendermode
url: https://developer.apple.com/documentation/quartzcore/caemitterlayerrendermode
kind: struct
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# CAEmitterLayerRenderMode

*Structure*

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
struct CAEmitterLayerRenderMode
```

## Topics

### Initializers

- [`init(rawValue:)`](caemitterlayerrendermode/init(rawvalue_)~856649.md)

### Type Properties

- [`additive`](caemitterlayerrendermode/additive.md) — The particles are rendered using source-additive compositing.
- [`backToFront`](caemitterlayerrendermode/backtofront.md) — Particles are rendered from back to front, sorted by z-position. This mode uses source-over compositing.
- [`oldestFirst`](caemitterlayerrendermode/oldestfirst.md) — Particles are rendered oldest first. This mode uses source-over compositing.
- [`oldestLast`](caemitterlayerrendermode/oldestlast.md) — Particles are rendered oldest last. This mode uses source-over compositing.
- [`unordered`](caemitterlayerrendermode/unordered.md) — Particles are rendered unordered. This mode uses source-over compositing.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CAAnimationCalculationMode`](caanimationcalculationmode.md)
- [`CAAnimationRotationMode`](caanimationrotationmode.md)
- [`CAEmitterLayerEmitterMode`](caemitterlayeremittermode.md)
- [`CAEmitterLayerEmitterShape`](caemitterlayeremittershape.md)
- [`CAGradientLayerType`](cagradientlayertype.md)
- [`CALayerContentsFilter`](calayercontentsfilter.md)
- [`CALayerContentsFormat`](calayercontentsformat.md)
- [`CALayerContentsGravity`](calayercontentsgravity.md)
- [`CALayerCornerCurve`](calayercornercurve.md)
- [`CAMediaTimingFillMode`](camediatimingfillmode.md)
- [`CAMediaTimingFunctionName`](camediatimingfunctionname.md)
- [`CAScrollLayerScrollMode`](cascrolllayerscrollmode.md)
- [`CAShapeLayerFillRule`](cashapelayerfillrule.md)
- [`CAShapeLayerLineCap`](cashapelayerlinecap.md)
- [`CAShapeLayerLineJoin`](cashapelayerlinejoin.md)
