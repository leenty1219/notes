---
title: "CIFlashTransition"
path: /documentation/coreimage/ciflashtransition
url: https://developer.apple.com/documentation/coreimage/ciflashtransition
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFlashTransition

*Protocol*

The properties you use to configure a flash transition filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIFlashTransition : CITransitionFilter
```

## Topics

### Instance Properties

- [`center`](ciflashtransition/center.md) — The x and y position to use as the center of the effect.
- [`color`](ciflashtransition/color.md) — The color of the light rays emanating from the flash.
- [`extent`](ciflashtransition/extent.md) — The extent of the flash.
- [`fadeThreshold`](ciflashtransition/fadethreshold.md) — The amount of fade between the flash and the target image.
- [`maxStriationRadius`](ciflashtransition/maxstriationradius.md) — The radius of the light rays emanating from the flash.
- [`striationContrast`](ciflashtransition/striationcontrast.md) — The contrast of the light rays emanating from the flash.
- [`striationStrength`](ciflashtransition/striationstrength.md) — The strength of the light rays emanating from the flash.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.

## See Also

### Related Documentation

- [`flashTransition()`](cifilter-swift.class/flashtransition().md) — Creates a flash of light to transition between two images.

### Protocols

- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CIAccordionFoldTransition`](ciaccordionfoldtransition.md) — The properties you use to configure an accordion fold transition filter.
- [`CICopyMachineTransition`](cicopymachinetransition.md) — The properties you use to configure a copy machine transition filter.
- [`CIDisintegrateWithMaskTransition`](cidisintegratewithmasktransition.md) — The properties you use to configure a disintegrate-with-mask transition filter.
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIPageCurlTransition`](cipagecurltransition.md) — The properties you use to configure a page curl transition filter.
- [`CIPageCurlWithShadowTransition`](cipagecurlwithshadowtransition.md) — The properties you use to configure a page-curl-with-shadow transition filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
