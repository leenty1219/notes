---
title: "exit"
path: /documentation/corefoundation/cfrunloopactivity/exit
url: https://developer.apple.com/documentation/corefoundation/cfrunloopactivity/exit
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# exit

*Type Property*

The exit of the run loop, after exiting the event processing loop. This activity occurs once for each call to [`CFRunLoopRun()`](../cfrunlooprun().md) and [`CFRunLoopRunInMode(_:_:_:)`](../cfrunloopruninmode(______)~4fe9bb.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var exit: CFRunLoopActivity { get }
```

## See Also

### Constants

- [`entry`](entry.md) — The entrance of the run loop, before entering the event processing loop. This activity occurs once for each call to [`CFRunLoopRun()`](../cfrunlooprun().md) and [`CFRunLoopRunInMode(_:_:_:)`](../cfrunloopruninmode(______)~4fe9bb.md).
- [`beforeTimers`](beforetimers.md) — Inside the event processing loop before any timers are processed.
- [`beforeSources`](beforesources.md) — Inside the event processing loop before any sources are processed.
- [`beforeWaiting`](beforewaiting.md)
- [`afterWaiting`](afterwaiting.md) — Inside the event processing loop after the run loop wakes up, but before processing the event that woke it up. This activity occurs only if the run loop did in fact go to sleep during the current loop.
- [`allActivities`](allactivities.md) — A combination of all the preceding stages.
