---
title: "isMinimumDurationRestricted"
path: /documentation/healthkit/hksampletype/isminimumdurationrestricted
url: https://developer.apple.com/documentation/healthkit/hksampletype/isminimumdurationrestricted
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isMinimumDurationRestricted

*Instance Property*

A Boolean value that indicates whether samples of this type have a minimum time interval between the start and end dates.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isMinimumDurationRestricted: Bool { get }
```

## See Also

### Checking the Duration Restriction

- [`minimumAllowedDuration`](minimumallowedduration.md) — The minimum duration if the sample type has a restricted duration.
- [`isMaximumDurationRestricted`](ismaximumdurationrestricted.md) — A Boolean value that indicates whether samples of this type have a maximum time interval between the start and end dates.
- [`maximumAllowedDuration`](maximumallowedduration.md) — The maximum duration if the sample type has a restricted duration.
