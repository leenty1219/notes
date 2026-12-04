---
title: "instanceBlueOffset"
path: /documentation/quartzcore/careplicatorlayer/instanceblueoffset
url: https://developer.apple.com/documentation/quartzcore/careplicatorlayer/instanceblueoffset
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# instanceBlueOffset

*Instance Property*

Defines the offset added to the blue component of the color for each replicated instance. Animatable.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var instanceBlueOffset: Float { get set }
```

## Discussion

The `instanceBlueOffset` is added to the blue color component of instance `k-1` to produce the modulation color of instance k.

Default is `0.0`.

## See Also

### Accessing Instance Color Values

- [`instanceColor`](instancecolor.md) — Defines the color used to multiply the source object. Animatable.
- [`instanceRedOffset`](instanceredoffset.md) — Defines the offset added to the red component of the color for each replicated instance. Animatable.
- [`instanceGreenOffset`](instancegreenoffset.md) — Defines the offset added to the green component of the color for each replicated instance. Animatable.
- [`instanceAlphaOffset`](instancealphaoffset.md) — Defines the offset added to the alpha component of the color for each replicated instance. Animatable.
