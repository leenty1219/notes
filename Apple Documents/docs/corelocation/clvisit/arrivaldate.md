---
title: "arrivalDate"
path: /documentation/corelocation/clvisit/arrivaldate
url: https://developer.apple.com/documentation/corelocation/clvisit/arrivaldate
kind: property
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# arrivalDate

*Instance Property*

The approximate time at which the user arrived at the specified location.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var arrivalDate: Date { get }
```

## Discussion

When the visit object does not include arrival information, this property is set to the date returned by the [`distantPast`](../../foundation/nsdate/distantpast.md) method of [`NSDate`](../../foundation/nsdate.md).

## See Also

### Getting the visit duration

- [`departureDate`](departuredate.md) — The approximate time at which the user left the specified location.
