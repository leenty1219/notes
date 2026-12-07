---
title: "CIPageCurlWithShadowTransition"
path: /documentation/coreimage/cipagecurlwithshadowtransition
url: https://developer.apple.com/documentation/coreimage/cipagecurlwithshadowtransition
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIPageCurlWithShadowTransition

*Protocol*

The properties you use to configure a page-curl-with-shadow transition filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIPageCurlWithShadowTransition : CITransitionFilter
```

## Topics

### Instance Properties

- [`angle`](cipagecurlwithshadowtransition/angle.md) — The angle of the curling page.
- [`backsideImage`](cipagecurlwithshadowtransition/backsideimage.md) — The image that appears on the back of the source image as the page curls to reveal the target image.
- [`extent`](cipagecurlwithshadowtransition/extent.md) — The extent of the effect.
- [`radius`](cipagecurlwithshadowtransition/radius.md) — The radius of the curl.
- [`shadowAmount`](cipagecurlwithshadowtransition/shadowamount.md) — The strength of the shadow.
- [`shadowExtent`](cipagecurlwithshadowtransition/shadowextent.md) — The rectagular portion of input image that casts a shadow.
- [`shadowSize`](cipagecurlwithshadowtransition/shadowsize.md) — The maximum size, in pixels, of the shadow.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.

## See Also

### Related Documentation

- [`pageCurlWithShadowTransition()`](cifilter-swift.class/pagecurlwithshadowtransition().md) — Simulates the curl of a page, revealing the target image with added shadow.

### Protocols

- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CIAccordionFoldTransition`](ciaccordionfoldtransition.md) — The properties you use to configure an accordion fold transition filter.
- [`CICopyMachineTransition`](cicopymachinetransition.md) — The properties you use to configure a copy machine transition filter.
- [`CIDisintegrateWithMaskTransition`](cidisintegratewithmasktransition.md) — The properties you use to configure a disintegrate-with-mask transition filter.
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIFlashTransition`](ciflashtransition.md) — The properties you use to configure a flash transition filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIPageCurlTransition`](cipagecurltransition.md) — The properties you use to configure a page curl transition filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
