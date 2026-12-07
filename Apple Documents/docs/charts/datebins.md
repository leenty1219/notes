---
title: "DateBins"
path: /documentation/charts/datebins
url: https://developer.apple.com/documentation/charts/datebins
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# DateBins

*Structure*

A collection of bins for a chart that plots data against dates.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct DateBins
```

## Topics

### Initializers

- [`init(data:desiredCount:calendar:)`](datebins/init(data_desiredcount_calendar_)~1b0f06.md) — Automatically determine the bins from data.
- [`init(range:desiredCount:calendar:)`](datebins/init(range_desiredcount_calendar_)~06cbf8.md) — Automatically determine the bins from a range of data.
- [`init(thresholds:)`](datebins/init(thresholds_)~a3f549.md) — Creates N-1 bins with the given N `thresholds`.
- [`init(timeInterval:range:)`](datebins/init(timeinterval_range_)~38a0bc.md) — Creates uniform bins covering the given range. The first bin starts at the lower bound of the range.
- [`init(unit:by:range:calendar:)`](datebins/init(unit_by_range_calendar_)~213b8c.md) — Creates uniform bins covering the given range.

### Instance Properties

- [`thresholds`](datebins/thresholds.md) — Find the bin thresholds.

### Instance Methods

- [`index(for:)`](datebins/index(for_)~865640.md) — Returns the bin index for the given value.

## Relationships

### Conforms To

- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Data bins

- [`NumberBins`](numberbins.md) — A collection of bins for a chart that plots data against numbers.
- [`ChartBinRange`](chartbinrange.md) — The range of data that a single bin of a chart represents.
