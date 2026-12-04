---
title: "departureDate"
path: /documentation/corelocation/clvisit/departuredate
url: https://developer.apple.com/documentation/corelocation/clvisit/departuredate
kind: property
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# departureDate

*Instance Property*

The approximate time at which the user left the specified location.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var departureDate: Date { get }
```

## Discussion

When the visit object does not include departure information, this property is set to the date returned by the [`distantFuture`](../../foundation/nsdate/distantfuture.md) method of [`NSDate`](../../foundation/nsdate.md).

## See Also

### Getting the visit duration

- [`arrivalDate`](arrivaldate.md) — The approximate time at which the user arrived at the specified location.
