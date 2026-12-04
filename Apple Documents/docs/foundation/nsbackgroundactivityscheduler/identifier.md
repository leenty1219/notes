---
title: "identifier"
path: /documentation/foundation/nsbackgroundactivityscheduler/identifier
url: https://developer.apple.com/documentation/foundation/nsbackgroundactivityscheduler/identifier
kind: property
module: Foundation
platforms: "macOS 10.10+"
---

# identifier

*Instance Property*

A unique reverse DNS notation string, such as `com.example.MyApp.updatecheck`, that identifies the activity.

**Availability:** macOS 10.10+

```swift
var identifier: String { get }
```

## Discussion

This string should remain constant for an activity across launches of your app because the system uses this unique identifier to track the number of times the activity has run and to improve the heuristics for deciding when to run it again in the future. `nil` and zero-length strings are not allowed. See [Configure Scheduler Properties](../nsbackgroundactivityscheduler.md#Configure-Scheduler-Properties).

## See Also

### Related Documentation

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Initializes a background activity scheduler object with a specified unique identifier.

### Background Scheduler Attributes

- [`repeats`](repeats.md) — A Boolean value indicating whether the activity should be rescheduled after it completes.
- [`interval`](interval.md) — An integer providing a suggested interval between scheduling and invoking the activity.
- [`qualityOfService`](qualityofservice.md) — A value of type `NSQualityOfService`, which controls how aggressively the system schedules the activity.
- [`shouldDefer`](shoulddefer.md) — A Boolean value indicating whether your app should stop performing background activity and resume at a more optimal time.
- [`tolerance`](tolerance.md) — A value of type [`TimeInterval`](../timeinterval.md), which specifies a range of time during which the background activity may occur.
