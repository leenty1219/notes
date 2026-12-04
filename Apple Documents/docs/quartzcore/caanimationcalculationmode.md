---
title: "CAAnimationCalculationMode"
path: /documentation/quartzcore/caanimationcalculationmode
url: https://developer.apple.com/documentation/quartzcore/caanimationcalculationmode
kind: struct
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAAnimationCalculationMode

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
struct CAAnimationCalculationMode
```

## Topics

### Initializers

- [`init(rawValue:)`](caanimationcalculationmode/init(rawvalue_)~856649.md)

### Type Properties

- [`cubic`](caanimationcalculationmode/cubic.md) — Smooth spline calculation between keyframe values.
- [`cubicPaced`](caanimationcalculationmode/cubicpaced.md) — Cubic keyframe values are interpolated to produce an even pace throughout the animation.
- [`discrete`](caanimationcalculationmode/discrete.md) — Each keyframe value is used in turn, no interpolated values are calculated.
- [`linear`](caanimationcalculationmode/linear.md) — Simple linear calculation between keyframe values.
- [`paced`](caanimationcalculationmode/paced.md) — Linear keyframe values are interpolated to produce an even pace throughout the animation.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CAAnimationRotationMode`](caanimationrotationmode.md)
- [`CAEmitterLayerEmitterMode`](caemitterlayeremittermode.md)
- [`CAEmitterLayerEmitterShape`](caemitterlayeremittershape.md)
- [`CAEmitterLayerRenderMode`](caemitterlayerrendermode.md)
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
