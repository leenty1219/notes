---
title: "shadowOpacity"
path: /documentation/quartzcore/calayer/shadowopacity
url: https://developer.apple.com/documentation/quartzcore/calayer/shadowopacity
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# shadowOpacity

*Instance Property*

The opacity of the layer’s shadow. Animatable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var shadowOpacity: Float { get set }
```

## Discussion

The value in this property must be in the range `0.0` (transparent) to `1.0` (opaque). The default value of this property is `0.0`.

## See Also

### Modifying the layer’s appearance

- [`contentsGravity`](contentsgravity.md) — A constant that specifies how the layer’s contents are positioned or scaled within its bounds.
- [Contents Gravity Values](../contents-gravity-values.md) — The contents gravity constants specify the position of the content object when the layer bounds is larger than the bounds of the content object. They are used by the [`contentsGravity`](contentsgravity.md) property.
- [`opacity`](opacity.md) — The opacity of the receiver. Animatable.
- [`isHidden`](ishidden.md) — A Boolean indicating whether the layer is displayed. Animatable.
- [`masksToBounds`](maskstobounds.md) — A Boolean indicating whether sublayers are clipped to the layer’s bounds. Animatable.
- [`mask`](mask.md) — An optional layer whose alpha channel is used to mask the layer’s content.
- [`isDoubleSided`](isdoublesided.md) — A Boolean indicating whether the layer displays its content when facing away from the viewer. Animatable.
- [`cornerRadius`](cornerradius.md) — The radius to use when drawing rounded corners for the layer’s background. Animatable.
- [`maskedCorners`](maskedcorners.md)
- [`CACornerMask`](../cacornermask.md)
- [`borderWidth`](borderwidth.md) — The width of the layer’s border. Animatable.
- [`borderColor`](bordercolor.md) — The color of the layer’s border. Animatable.
- [`backgroundColor`](backgroundcolor.md) — The background color of the receiver. Animatable.
- [`shadowRadius`](shadowradius.md) — The blur radius (in points) used to render the layer’s shadow. Animatable.
- [`shadowOffset`](shadowoffset.md) — The offset (in points) of the layer’s shadow. Animatable.
