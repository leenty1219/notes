---
title: "CICopyMachineTransition"
path: /documentation/coreimage/cicopymachinetransition
url: https://developer.apple.com/documentation/coreimage/cicopymachinetransition
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CICopyMachineTransition

*Protocol*

The properties you use to configure a copy machine transition filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CICopyMachineTransition : CITransitionFilter
```

## Topics

### Instance Properties

- [`angle`](cicopymachinetransition/angle.md) — The angle of the copier light.
- [`color`](cicopymachinetransition/color.md) — The color of the copier light.
- [`extent`](cicopymachinetransition/extent.md) — A rectangle that defines the extent of the effect.
- [`opacity`](cicopymachinetransition/opacity.md) — The opacity of the copier light.
- [`width`](cicopymachinetransition/width.md) — The width of the copier light.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.

## See Also

### Related Documentation

- [`copyMachineTransition()`](cifilter-swift.class/copymachinetransition().md) — Simulates the effect of a copy machine scanner light to transiton between two images.

### Protocols

- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CIAccordionFoldTransition`](ciaccordionfoldtransition.md) — The properties you use to configure an accordion fold transition filter.
- [`CIDisintegrateWithMaskTransition`](cidisintegratewithmasktransition.md) — The properties you use to configure a disintegrate-with-mask transition filter.
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIFlashTransition`](ciflashtransition.md) — The properties you use to configure a flash transition filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIPageCurlTransition`](cipagecurltransition.md) — The properties you use to configure a page curl transition filter.
- [`CIPageCurlWithShadowTransition`](cipagecurlwithshadowtransition.md) — The properties you use to configure a page-curl-with-shadow transition filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
