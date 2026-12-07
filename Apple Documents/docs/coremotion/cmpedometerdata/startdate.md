---
title: "startDate"
path: /documentation/coremotion/cmpedometerdata/startdate
url: https://developer.apple.com/documentation/coremotion/cmpedometerdata/startdate
kind: property
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# startDate

*Instance Property*

The start time for the pedometer data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
var startDate: Date { get }
```

## Discussion

The `startDate` and [`endDate`](enddate.md) represent the period of time over which the pedometer data was gathered.

## See Also

### Getting the Dates

- [`endDate`](enddate.md) — The end time for the pedometer data.
