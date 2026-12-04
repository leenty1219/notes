---
title: "interval"
path: /documentation/foundation/nsbackgroundactivityscheduler/interval
url: https://developer.apple.com/documentation/foundation/nsbackgroundactivityscheduler/interval
kind: property
module: Foundation
platforms: "macOS 10.10+"
---

# interval

*Instance Property*

An integer providing a suggested interval between scheduling and invoking the activity.

**Availability:** macOS 10.10+

```swift
var interval: TimeInterval { get set }
```

## Discussion

For repeating activities, the value of this property is also the suggested interval between invocations. See [Configure Scheduler Properties](../nsbackgroundactivityscheduler.md#Configure-Scheduler-Properties).

## See Also

### Background Scheduler Attributes

- [`identifier`](identifier.md) — A unique reverse DNS notation string, such as `com.example.MyApp.updatecheck`, that identifies the activity.
- [`repeats`](repeats.md) — A Boolean value indicating whether the activity should be rescheduled after it completes.
- [`qualityOfService`](qualityofservice.md) — A value of type `NSQualityOfService`, which controls how aggressively the system schedules the activity.
- [`shouldDefer`](shoulddefer.md) — A Boolean value indicating whether your app should stop performing background activity and resume at a more optimal time.
- [`tolerance`](tolerance.md) — A value of type [`TimeInterval`](../timeinterval.md), which specifies a range of time during which the background activity may occur.
