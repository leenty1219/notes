---
title: "CAMediaTimingFillMode"
path: /documentation/quartzcore/camediatimingfillmode
url: https://developer.apple.com/documentation/quartzcore/camediatimingfillmode
kind: struct
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAMediaTimingFillMode

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
struct CAMediaTimingFillMode
```

## Topics

### Initializers

- [`init(rawValue:)`](camediatimingfillmode/init(rawvalue_)~856649.md)

### Type Properties

- [`backwards`](camediatimingfillmode/backwards.md) — The receiver clamps values before zero to zero when the animation is completed.
- [`both`](camediatimingfillmode/both.md) — The receiver clamps values at both ends of the object’s time space
- [`forwards`](camediatimingfillmode/forwards.md) — The receiver remains visible in its final state when the animation is completed.
- [`removed`](camediatimingfillmode/removed.md) — The receiver is removed from the presentation when the animation is completed.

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
- [`CAEmitterLayerRenderMode`](caemitterlayerrendermode.md)
- [`CAGradientLayerType`](cagradientlayertype.md)
- [`CALayerContentsFilter`](calayercontentsfilter.md)
- [`CALayerContentsFormat`](calayercontentsformat.md)
- [`CALayerContentsGravity`](calayercontentsgravity.md)
- [`CALayerCornerCurve`](calayercornercurve.md)
- [`CAMediaTimingFunctionName`](camediatimingfunctionname.md)
- [`CAScrollLayerScrollMode`](cascrolllayerscrollmode.md)
- [`CAShapeLayerFillRule`](cashapelayerfillrule.md)
- [`CAShapeLayerLineCap`](cashapelayerlinecap.md)
- [`CAShapeLayerLineJoin`](cashapelayerlinejoin.md)
