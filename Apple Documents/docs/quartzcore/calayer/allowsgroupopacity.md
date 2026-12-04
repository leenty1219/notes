---
title: "allowsGroupOpacity"
path: /documentation/quartzcore/calayer/allowsgroupopacity
url: https://developer.apple.com/documentation/quartzcore/calayer/allowsgroupopacity
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# allowsGroupOpacity

*Instance Property*

A Boolean indicating whether the layer is allowed to composite itself as a group separate from its parent.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var allowsGroupOpacity: Bool { get set }
```

## Discussion

When the value is [`true`](../../swift/true.md) and the layer’s opacity property value is less than `1.0`, the layer is allowed to composite itself as a group separate from its parent. This gives correct results when the layer contains multiple opaque components, but may reduce performance.

The default value is read from the boolean `UIViewGroupOpacity` property in the main bundle’s `Info.plist` file. If no value is found, the default value is [`true`](../../swift/true.md) for apps linked against the iOS 7 SDK or later and [`false`](../../swift/false.md) for apps linked against an earlier SDK.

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
- [`shadowOpacity`](shadowopacity.md) — The opacity of the layer’s shadow. Animatable.
- [`shadowRadius`](shadowradius.md) — The blur radius (in points) used to render the layer’s shadow. Animatable.
