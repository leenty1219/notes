---
title: "HKQueryOptionNone"
path: /documentation/healthkit/hkqueryoptions/hkqueryoptionnone
url: https://developer.apple.com/documentation/healthkit/hkqueryoptions/hkqueryoptionnone
kind: case
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQueryOptionNone

*Enumeration Case*

The sample’s time period must overlap part of the target time period.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```occ
HKQueryOptionNone
```

## Discussion

The sample’s end time must be equal to or later than the target’s start time, and the sample’s start time must be earlier than the target’s end time.

## See Also

### Constants

- [`strictStartDate`](strictstartdate.md) — The sample’s start time must fall within the target time period.
- [`strictEndDate`](strictenddate.md) — The sample’s end time must fall within the target time period.
