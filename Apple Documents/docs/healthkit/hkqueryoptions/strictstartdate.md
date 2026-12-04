---
title: "strictStartDate"
path: /documentation/healthkit/hkqueryoptions/strictstartdate
url: https://developer.apple.com/documentation/healthkit/hkqueryoptions/strictstartdate
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# strictStartDate

*Type Property*

The sample’s start time must fall within the target time period.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var strictStartDate: HKQueryOptions { get }
```

## Discussion

The sample’s start time must be equal to or later than the target’s start time, and the sample’s start time must also be earlier than the target’s end time.

## See Also

### Constants

- [`strictEndDate`](strictenddate.md) — The sample’s end time must fall within the target time period.
