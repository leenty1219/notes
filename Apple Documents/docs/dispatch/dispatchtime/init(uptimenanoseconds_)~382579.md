---
title: "init(uptimeNanoseconds:)"
path: /documentation/dispatch/dispatchtime/init(uptimenanoseconds:)
url: https://developer.apple.com/documentation/dispatch/dispatchtime/init(uptimenanoseconds:)
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(uptimeNanoseconds:)

*Initializer*

Creates a time relative to the amount of time the system has been running.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(uptimeNanoseconds: UInt64)
```

## Parameters

- `uptimeNanoseconds`: The number of nanoseconds since boot, excluding any time the system spent asleep.

## Discussion

On Apple platforms, this clock is the same as the value returned by [`mach_absolute_time`](../../kernel/1462446-mach_absolute_time.md) when converted into nanoseconds.
