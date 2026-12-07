---
title: "init(type:date:metadata:)"
path: /documentation/healthkit/hkworkoutevent/init(type:date:metadata:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutevent/init(type:date:metadata:)
kind: init
module: HealthKit
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# init(type:date:metadata:)

*Initializer*

Instantiates and returns a new workout event with the specified type, date, and metadata.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
convenience init(type: HKWorkoutEventType, date: Date, metadata: [String : Any])
```

## Parameters

- `type`: The type of workout event. For a description of possible events, see [`HKWorkoutEventType`](../hkworkouteventtype.md).
- `date`: The time when the transition occurred. For a pause event, this date indicates the start of the break. For a resume event, this date indicates the end of the break. You must use a date between the starting and ending dates of the workout that you intend to modify.
- `metadata`: The metadata associated with the workout event.

## See Also

### Deprecated

- [`init(type:date:)`](init(type_date_)~e2f23c.md) — Instantiates and returns a new workout event with the specified type and date. *(deprecated)*
- [`date`](date.md) — The time when the transition occurred. *(deprecated)*
