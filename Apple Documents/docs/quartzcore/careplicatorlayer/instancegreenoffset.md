---
title: "instanceGreenOffset"
path: /documentation/quartzcore/careplicatorlayer/instancegreenoffset
url: https://developer.apple.com/documentation/quartzcore/careplicatorlayer/instancegreenoffset
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# instanceGreenOffset

*Instance Property*

Defines the offset added to the green component of the color for each replicated instance. Animatable.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var instanceGreenOffset: Float { get set }
```

## Discussion

The `instanceGreenOffset` is added to the green color component of instance `k-1` to produce the modulation color of instance k.

Default is `0.0`.

## See Also

### Accessing Instance Color Values

- [`instanceColor`](instancecolor.md) — Defines the color used to multiply the source object. Animatable.
- [`instanceRedOffset`](instanceredoffset.md) — Defines the offset added to the red component of the color for each replicated instance. Animatable.
- [`instanceBlueOffset`](instanceblueoffset.md) — Defines the offset added to the blue component of the color for each replicated instance. Animatable.
- [`instanceAlphaOffset`](instancealphaoffset.md) — Defines the offset added to the alpha component of the color for each replicated instance. Animatable.
