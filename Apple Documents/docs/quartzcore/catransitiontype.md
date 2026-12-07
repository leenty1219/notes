---
title: "CATransitionType"
path: /documentation/quartzcore/catransitiontype
url: https://developer.apple.com/documentation/quartzcore/catransitiontype
kind: struct
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransitionType

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
struct CATransitionType
```

## Topics

### Initializers

- [`init(rawValue:)`](catransitiontype/init(rawvalue_)~856649.md)

### Type Properties

- [`fade`](catransitiontype/fade.md) — The layer’s content fades as it becomes visible or hidden.
- [`moveIn`](catransitiontype/movein.md) — The layer’s content slides into place over any existing content.
- [`push`](catransitiontype/push.md) — The layer’s content pushes any existing content as it slides into place.
- [`reveal`](catransitiontype/reveal.md) — The layer’s content is revealed gradually in the direction specified by the transition subtype.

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
- [`CAMediaTimingFunctionName`](camediatimingfunctionname.md)
- [`CAScrollLayerScrollMode`](cascrolllayerscrollmode.md)
- [`CAShapeLayerFillRule`](cashapelayerfillrule.md)
- [`CAShapeLayerLineCap`](cashapelayerlinecap.md)
