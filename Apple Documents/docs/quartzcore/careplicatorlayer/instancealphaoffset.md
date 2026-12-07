---
title: "instanceAlphaOffset"
path: /documentation/quartzcore/careplicatorlayer/instancealphaoffset
url: https://developer.apple.com/documentation/quartzcore/careplicatorlayer/instancealphaoffset
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# instanceAlphaOffset

*Instance Property*

Defines the offset added to the alpha component of the color for each replicated instance. Animatable.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var instanceAlphaOffset: Float { get set }
```

## Discussion

The `instanceAlphaOffset` is added to the alpha color component of instance `k-1` to produce the modulation color of instance k.

Default is `0.0`.

## See Also

### Accessing Instance Color Values

- [`instanceColor`](instancecolor.md) — Defines the color used to multiply the source object. Animatable.
- [`instanceRedOffset`](instanceredoffset.md) — Defines the offset added to the red component of the color for each replicated instance. Animatable.
- [`instanceGreenOffset`](instancegreenoffset.md) — Defines the offset added to the green component of the color for each replicated instance. Animatable.
- [`instanceBlueOffset`](instanceblueoffset.md) — Defines the offset added to the blue component of the color for each replicated instance. Animatable.
