---
title: "CAMediaTimingFunctionName"
path: /documentation/quartzcore/camediatimingfunctionname
url: https://developer.apple.com/documentation/quartzcore/camediatimingfunctionname
kind: struct
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAMediaTimingFunctionName

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
struct CAMediaTimingFunctionName
```

## Topics

### Initializers

- [`init(rawValue:)`](camediatimingfunctionname/init(rawvalue_)~856649.md)

### Type Properties

- [`default`](camediatimingfunctionname/default.md) — The system default timing function. Use this function to ensure that the timing of your animations matches that of most system animations.
- [`easeIn`](camediatimingfunctionname/easein.md) — Ease-in pacing, which causes an animation to begin slowly and then speed up as it progresses.
- [`easeInEaseOut`](camediatimingfunctionname/easeineaseout.md) — Ease-in-ease-out pacing, which causes an animation to begin slowly, accelerate through the middle of its duration, and then slow again before completing.
- [`easeOut`](camediatimingfunctionname/easeout.md) — Ease-out pacing, which causes an animation to begin quickly and then slow as it progresses.
- [`linear`](camediatimingfunctionname/linear.md) — Linear pacing, which causes an animation to occur evenly over its duration.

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
- [`CAMediaTimingFillMode`](camediatimingfillmode.md)
- [`CAScrollLayerScrollMode`](cascrolllayerscrollmode.md)
- [`CAShapeLayerFillRule`](cashapelayerfillrule.md)
- [`CAShapeLayerLineCap`](cashapelayerlinecap.md)
- [`CAShapeLayerLineJoin`](cashapelayerlinejoin.md)
