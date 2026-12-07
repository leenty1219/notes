---
title: "insert(_:for:)"
path: /documentation/healthkit/hkquantityseriessamplebuilder/insert(_:for:)
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/insert(_:for:)
kind: method
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# insert(_:for:)

*Instance Method*

Adds a new quantity to the series with the provided date interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func insert(_ quantity: HKQuantity, for dateInterval: DateInterval) throws
```

## Parameters

- `quantity`: The quantity to insert.
- `dateInterval`: The date interval associated with the quantity. If the interval’s [`start`](../../foundation/dateinterval/start.md) parameter is the same as the start date for a previously provided quantity, this quantity replaces the previous one. This method fails with an [`HKError.Code.errorInvalidArgument`](../hkerror/code/errorinvalidargument.md) error if the date parameter is earlier than the series builder’s [`startDate`](startdate.md) property.

## Discussion

Use this method to add a quantity to the series. The quantity must have a unit that is compatible with the series builder’s quantity type (see [`is(compatibleWith:)`](../hkquantitytype/is(compatiblewith_)~26b570.md)).

> **Note**
>
>  You can insert quantities in any order. The builder sorts them by the date interval’s [`startDate`](../../foundation/nsdateinterval/startdate.md) property when you finish the series.

## See Also

### Adding Values

- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Adds a new quantity to the series at the provided date and time.
