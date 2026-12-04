---
title: "date"
path: /documentation/healthkit/hkworkoutevent/date
url: https://developer.apple.com/documentation/healthkit/hkworkoutevent/date
kind: property
module: HealthKit
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# date

*Instance Property*

The time when the transition occurred.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
var date: Date { get }
```

## Discussion

For a pause event, this date indicates the start of the break. For a resume event, this date indicates the end of the break. You must use a date between the starting and ending dates of the workout that you intend to modify.

## See Also

### Deprecated

- [`init(type:date:)`](init(type_date_)~e2f23c.md) — Instantiates and returns a new workout event with the specified type and date. *(deprecated)*
- [`init(type:date:metadata:)`](init(type_date_metadata_)~0d2496.md) — Instantiates and returns a new workout event with the specified type, date, and metadata. *(deprecated)*
