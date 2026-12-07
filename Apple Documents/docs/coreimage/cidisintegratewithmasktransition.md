---
title: "CIDisintegrateWithMaskTransition"
path: /documentation/coreimage/cidisintegratewithmasktransition
url: https://developer.apple.com/documentation/coreimage/cidisintegratewithmasktransition
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIDisintegrateWithMaskTransition

*Protocol*

The properties you use to configure a disintegrate-with-mask transition filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIDisintegrateWithMaskTransition : CITransitionFilter
```

## Topics

### Instance Properties

- [`maskImage`](cidisintegratewithmasktransition/maskimage.md) — An image that defines the shape to use when disintegrating from the source to the target image.
- [`shadowDensity`](cidisintegratewithmasktransition/shadowdensity.md) — The density of the shadow the mask creates.
- [`shadowOffset`](cidisintegratewithmasktransition/shadowoffset.md) — The offset of the shadow the mask creates.
- [`shadowRadius`](cidisintegratewithmasktransition/shadowradius.md) — The radius of the shadow the mask creates.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.

## See Also

### Related Documentation

- [`disintegrateWithMaskTransition()`](cifilter-swift.class/disintegratewithmasktransition().md) — Transitions between two images using a mask image.

### Protocols

- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CIAccordionFoldTransition`](ciaccordionfoldtransition.md) — The properties you use to configure an accordion fold transition filter.
- [`CICopyMachineTransition`](cicopymachinetransition.md) — The properties you use to configure a copy machine transition filter.
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIFlashTransition`](ciflashtransition.md) — The properties you use to configure a flash transition filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIPageCurlTransition`](cipagecurltransition.md) — The properties you use to configure a page curl transition filter.
- [`CIPageCurlWithShadowTransition`](cipagecurlwithshadowtransition.md) — The properties you use to configure a page-curl-with-shadow transition filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
