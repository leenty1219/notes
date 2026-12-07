---
title: "endDate"
path: /documentation/coremotion/cmpedometerdata/enddate
url: https://developer.apple.com/documentation/coremotion/cmpedometerdata/enddate
kind: property
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# endDate

*Instance Property*

The end time for the pedometer data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
var endDate: Date { get }
```

## Discussion

The [`startDate`](startdate.md) and `endDate` represent the period of time over which the pedometer data was gathered.

## See Also

### Getting the Dates

- [`startDate`](startdate.md) — The start time for the pedometer data.
