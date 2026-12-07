---
title: "CIAccordionFoldTransition"
path: /documentation/coreimage/ciaccordionfoldtransition
url: https://developer.apple.com/documentation/coreimage/ciaccordionfoldtransition
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIAccordionFoldTransition

*Protocol*

The properties you use to configure an accordion fold transition filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIAccordionFoldTransition : CITransitionFilter
```

## Topics

### Instance Properties

- [`bottomHeight`](ciaccordionfoldtransition/bottomheight.md) — The height of the accordion-fold part of the transition.
- [`foldShadowAmount`](ciaccordionfoldtransition/foldshadowamount.md) — A value that specifies the intensity of the shadow in the transtion.
- [`numberOfFolds`](ciaccordionfoldtransition/numberoffolds.md) — The number of folds used in the transition.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.

## See Also

### Related Documentation

- [`accordionFoldTransition()`](cifilter-swift.class/accordionfoldtransition().md) — Transitions by folding and crossfading an image to reveal the target image.

### Protocols

- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CICopyMachineTransition`](cicopymachinetransition.md) — The properties you use to configure a copy machine transition filter.
- [`CIDisintegrateWithMaskTransition`](cidisintegratewithmasktransition.md) — The properties you use to configure a disintegrate-with-mask transition filter.
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIFlashTransition`](ciflashtransition.md) — The properties you use to configure a flash transition filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIPageCurlTransition`](cipagecurltransition.md) — The properties you use to configure a page curl transition filter.
- [`CIPageCurlWithShadowTransition`](cipagecurlwithshadowtransition.md) — The properties you use to configure a page-curl-with-shadow transition filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
