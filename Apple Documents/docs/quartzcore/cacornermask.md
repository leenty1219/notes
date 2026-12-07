---
title: "CACornerMask"
path: /documentation/quartzcore/cacornermask
url: https://developer.apple.com/documentation/quartzcore/cacornermask
kind: struct
module: Core Animation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CACornerMask

*Structure*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
struct CACornerMask
```

## Topics

### Constants

- [`init(rawValue:)`](cacornermask/init(rawvalue_)~856649.md)
- [`layerMaxXMaxYCorner`](cacornermask/layermaxxmaxycorner.md)
- [`layerMaxXMinYCorner`](cacornermask/layermaxxminycorner.md)
- [`layerMinXMaxYCorner`](cacornermask/layerminxmaxycorner.md)
- [`layerMinXMinYCorner`](cacornermask/layerminxminycorner.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Modifying the layer’s appearance

- [`contentsGravity`](calayer/contentsgravity.md) — A constant that specifies how the layer’s contents are positioned or scaled within its bounds.
- [Contents Gravity Values](contents-gravity-values.md) — The contents gravity constants specify the position of the content object when the layer bounds is larger than the bounds of the content object. They are used by the [`contentsGravity`](calayer/contentsgravity.md) property.
- [`opacity`](calayer/opacity.md) — The opacity of the receiver. Animatable.
- [`isHidden`](calayer/ishidden.md) — A Boolean indicating whether the layer is displayed. Animatable.
- [`masksToBounds`](calayer/maskstobounds.md) — A Boolean indicating whether sublayers are clipped to the layer’s bounds. Animatable.
- [`mask`](calayer/mask.md) — An optional layer whose alpha channel is used to mask the layer’s content.
- [`isDoubleSided`](calayer/isdoublesided.md) — A Boolean indicating whether the layer displays its content when facing away from the viewer. Animatable.
- [`cornerRadius`](calayer/cornerradius.md) — The radius to use when drawing rounded corners for the layer’s background. Animatable.
- [`maskedCorners`](calayer/maskedcorners.md)
- [`borderWidth`](calayer/borderwidth.md) — The width of the layer’s border. Animatable.
- [`borderColor`](calayer/bordercolor.md) — The color of the layer’s border. Animatable.
- [`backgroundColor`](calayer/backgroundcolor.md) — The background color of the receiver. Animatable.
- [`shadowOpacity`](calayer/shadowopacity.md) — The opacity of the layer’s shadow. Animatable.
- [`shadowRadius`](calayer/shadowradius.md) — The blur radius (in points) used to render the layer’s shadow. Animatable.
- [`shadowOffset`](calayer/shadowoffset.md) — The offset (in points) of the layer’s shadow. Animatable.
