---
title: "CIPageCurlTransition"
path: /documentation/coreimage/cipagecurltransition
url: https://developer.apple.com/documentation/coreimage/cipagecurltransition
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIPageCurlTransition

*Protocol*

The properties you use to configure a page curl transition filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIPageCurlTransition : CITransitionFilter
```

## Topics

### Instance Properties

- [`angle`](cipagecurltransition/angle.md) — The angle of the curling page.
- [`backsideImage`](cipagecurltransition/backsideimage.md) — The image that appears on the back of the source image as the page curls to reveal the target image.
- [`extent`](cipagecurltransition/extent.md) — The extent of the effect.
- [`radius`](cipagecurltransition/radius.md) — The radius of the curl.
- [`shadingImage`](cipagecurltransition/shadingimage.md) — An image that looks like a shaded sphere enclosed in a square.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.

## See Also

### Related Documentation

- [`pageCurlTransition()`](cifilter-swift.class/pagecurltransition().md) — Simulates the curl of a page, revealing the target image.

### Protocols

- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CIAccordionFoldTransition`](ciaccordionfoldtransition.md) — The properties you use to configure an accordion fold transition filter.
- [`CICopyMachineTransition`](cicopymachinetransition.md) — The properties you use to configure a copy machine transition filter.
- [`CIDisintegrateWithMaskTransition`](cidisintegratewithmasktransition.md) — The properties you use to configure a disintegrate-with-mask transition filter.
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIFlashTransition`](ciflashtransition.md) — The properties you use to configure a flash transition filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIPageCurlWithShadowTransition`](cipagecurlwithshadowtransition.md) — The properties you use to configure a page-curl-with-shadow transition filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
