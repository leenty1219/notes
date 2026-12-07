---
title: "maximumAllowedDuration"
path: /documentation/healthkit/hksampletype/maximumallowedduration
url: https://developer.apple.com/documentation/healthkit/hksampletype/maximumallowedduration
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# maximumAllowedDuration

*Instance Property*

The maximum duration if the sample type has a restricted duration.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var maximumAllowedDuration: TimeInterval { get }
```

## Return Value

The maximum time interval between the sample’s [`startDate`](../hksample/startdate.md) and [`endDate`](../hksample/enddate.md) properties.

## Discussion

This method throws an exception if [`isMaximumDurationRestricted`](ismaximumdurationrestricted.md) is [`false`](../../swift/false.md).

## See Also

### Checking the Duration Restriction

- [`isMinimumDurationRestricted`](isminimumdurationrestricted.md) — A Boolean value that indicates whether samples of this type have a minimum time interval between the start and end dates.
- [`minimumAllowedDuration`](minimumallowedduration.md) — The minimum duration if the sample type has a restricted duration.
- [`isMaximumDurationRestricted`](ismaximumdurationrestricted.md) — A Boolean value that indicates whether samples of this type have a maximum time interval between the start and end dates.
