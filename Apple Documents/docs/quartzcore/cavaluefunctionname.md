---
title: "CAValueFunctionName"
path: /documentation/quartzcore/cavaluefunctionname
url: https://developer.apple.com/documentation/quartzcore/cavaluefunctionname
kind: struct
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# CAValueFunctionName

*Structure*

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
struct CAValueFunctionName
```

## Topics

### Initializers

- [`init(rawValue:)`](cavaluefunctionname/init(rawvalue_)~856649.md)

### Type Properties

- [`rotateX`](cavaluefunctionname/rotatex.md) — A value function that rotates by the input value, in radians, around the x-axis. This value function expects a single input value.
- [`rotateY`](cavaluefunctionname/rotatey.md) — A value function that rotates by the input value, in radians, around the y-axis. This value function expects a single input value.
- [`rotateZ`](cavaluefunctionname/rotatez.md) — A value function that rotates by the input value, in radians, around the z-axis. This value function expects a single input value.
- [`scale`](cavaluefunctionname/scale.md) — A value function scales by the input value along all three axis. Animations using this value transform function must provide animation values in an `NSArray` of three `NSNumber` instances that specify the (x, y, z) scale values.
- [`scaleX`](cavaluefunctionname/scalex.md) — A value function scales by the input value along the x-axis. Animations referencing this value transform function must provide a single animation value.
- [`scaleY`](cavaluefunctionname/scaley.md) — A value function scales by the input value along the y-axis. Animations referencing this value function must provide a single animation value.
- [`scaleZ`](cavaluefunctionname/scalez.md) — A value function that scales by the input value along the z-axis. Animations referencing this value function must provide a single animation value.
- [`translate`](cavaluefunctionname/translate.md) — A value function that translates by the input values along all three axis. Animations using this value transform function must provide animation values in an `NSArray` of three `NSNumber` instances that specify the (x, y, z) translate va...
- [`translateX`](cavaluefunctionname/translatex.md) — A value function translates by the input value along the x-axis. Animations referencing this value function must provide a single input value.
- [`translateY`](cavaluefunctionname/translatey.md) — A value function translates by the input value along the y-axis. Animations referencing this value function must provide a single input value.
- [`translateZ`](cavaluefunctionname/translatez.md) — A value function translates by the input value along the z-axis. Animations referencing this value function must provide a single input value.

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
