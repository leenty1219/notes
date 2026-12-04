---
title: "beforeWaiting"
path: /documentation/corefoundation/cfrunloopactivity/beforewaiting
url: https://developer.apple.com/documentation/corefoundation/cfrunloopactivity/beforewaiting
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# beforeWaiting

*Type Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var beforeWaiting: CFRunLoopActivity { get }
```

## Discussion

Inside the event processing loop before the run loop sleeps, waiting for a source or timer to fire. This activity does not occur if [`CFRunLoopRunInMode(_:_:_:)`](../cfrunloopruninmode(______)~4fe9bb.md) is called with a timeout of 0 seconds. It also does not occur in a particular iteration of the event processing loop if a version 0 source fires.

## See Also

### Constants

- [`entry`](entry.md) — The entrance of the run loop, before entering the event processing loop. This activity occurs once for each call to [`CFRunLoopRun()`](../cfrunlooprun().md) and [`CFRunLoopRunInMode(_:_:_:)`](../cfrunloopruninmode(______)~4fe9bb.md).
- [`beforeTimers`](beforetimers.md) — Inside the event processing loop before any timers are processed.
- [`beforeSources`](beforesources.md) — Inside the event processing loop before any sources are processed.
- [`afterWaiting`](afterwaiting.md) — Inside the event processing loop after the run loop wakes up, but before processing the event that woke it up. This activity occurs only if the run loop did in fact go to sleep during the current loop.
- [`exit`](exit.md) — The exit of the run loop, after exiting the event processing loop. This activity occurs once for each call to [`CFRunLoopRun()`](../cfrunlooprun().md) and [`CFRunLoopRunInMode(_:_:_:)`](../cfrunloopruninmode(______)~4fe9bb.md).
- [`allActivities`](allactivities.md) — A combination of all the preceding stages.
