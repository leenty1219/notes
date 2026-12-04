---
title: "color"
path: /documentation/quartzcore/caemittercell/color
url: https://developer.apple.com/documentation/quartzcore/caemittercell/color
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# color

*Instance Property*

The color of each emitted object. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var color: CGColor? { get set }
```

## Discussion

The specified color of the cell will vary by a random amount within the [`redRange`](redrange.md), [`greenRange`](greenrange.md), [`blueRange`](bluerange.md) and [`alphaRange`](alpharange.md)values over the lifetime of the cell. The [`redSpeed`](redspeed.md), [`greenSpeed`](greenspeed.md), [`blueSpeed`](bluespeed.md), and [`alphaSpeed`](alphaspeed.md) determine the rate of change.

The default value of this property is a color object set to opaque white.

## See Also

### Setting Emitter Cell Visual Attributes

- [`isEnabled`](isenabled.md) — A Boolean value indicating whether or not cells from this emitter are rendered.
- [`redRange`](redrange.md) — The amount by which the red color component of the cell can vary. Animatable.
- [`greenRange`](greenrange.md) — The amount by which the green color component of the cell can vary. Animatable.
- [`blueRange`](bluerange.md) — The amount by which the blue color component of the cell can vary. Animatable.
- [`alphaRange`](alpharange.md) — The amount by which the alpha component of the cell can vary. Animatable.
- [`redSpeed`](redspeed.md) — The speed, in seconds, at which the red color component changes over the lifetime of the cell. Animatable.
- [`greenSpeed`](greenspeed.md) — The speed, in seconds, at which the green color component changes over the lifetime of the cell. Animatable.
- [`blueSpeed`](bluespeed.md) — The speed, in seconds, at which the blue color component changes over the lifetime of the cell. Animatable.
- [`alphaSpeed`](alphaspeed.md) — The speed, in seconds, at which the alpha component changes over the lifetime of the cell. Animatable.
- [`magnificationFilter`](magnificationfilter.md) — The filter used when increasing the size of the content.
- [`minificationFilter`](minificationfilter.md) — The filter used when reducing the size of the content.
- [`minificationFilterBias`](minificationfilterbias.md) — The bias factor used by the minification filter to determine the levels of detail.
- [`scale`](scale.md) — Specifies the scale factor applied to the cell. Animatable.
- [`scaleRange`](scalerange.md) — Specifies the range over which the scale value can vary. Animatable.
- [`contentsScale`](contentsscale.md) — The scale factor of the cell contents.
