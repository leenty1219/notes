---
title: "insert(_:at:)"
path: /documentation/healthkit/hkquantityseriessamplebuilder/insert(_:at:)
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/insert(_:at:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# insert(_:at:)

*Instance Method*

Adds a new quantity to the series at the provided date and time.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
func insert(_ quantity: HKQuantity, at date: Date) throws
```

## Parameters

- `quantity`: The quantity to insert.
- `date`: The start date associated with the quantity. If this is the same start date as a previously provided quantity, this quantity replaces the previous one. This method fails with an [`HKError.Code.errorInvalidArgument`](../hkerror/code/errorinvalidargument.md) error if the `date` parameter is earlier than the series builder’s [`startDate`](startdate.md) property.

## Discussion

This method calls [`insert(_:for:)`](insert(__for_)~80ddac.md), passing a date interval with the provided start date, and a duration of `0`.

## See Also

### Adding Values

- [`insert(_:for:)`](insert(__for_)~80ddac.md) — Adds a new quantity to the series with the provided date interval.
