---
title: "endDate"
path: /documentation/coremotion/cmtremorresult/enddate
url: https://developer.apple.com/documentation/coremotion/cmtremorresult/enddate
kind: property
module: Core Motion
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+"
---

# endDate

*Instance Property*

The result’s end time and date.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+

```swift
var endDate: Date { get }
```

## Discussion

The result’s `endDate` is always one minute or less after the [`startDate`](startdate.md).

## See Also

### Reading the Time Interval

- [`startDate`](startdate.md) — The result’s start time and date.
