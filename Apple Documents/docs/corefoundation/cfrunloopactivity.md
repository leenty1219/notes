---
title: "CFRunLoopActivity"
path: /documentation/corefoundation/cfrunloopactivity
url: https://developer.apple.com/documentation/corefoundation/cfrunloopactivity
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopActivity

*Structure*

Run loop activity stages in which run loop observers can be scheduled.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFRunLoopActivity
```

## Overview

The run loop stages in which an observer is scheduled are selected when the observer is created with [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md).

## Topics

### Constants

- [`entry`](cfrunloopactivity/entry.md) — The entrance of the run loop, before entering the event processing loop. This activity occurs once for each call to [`CFRunLoopRun()`](cfrunlooprun().md) and [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md).
- [`beforeTimers`](cfrunloopactivity/beforetimers.md) — Inside the event processing loop before any timers are processed.
- [`beforeSources`](cfrunloopactivity/beforesources.md) — Inside the event processing loop before any sources are processed.
- [`beforeWaiting`](cfrunloopactivity/beforewaiting.md)
- [`afterWaiting`](cfrunloopactivity/afterwaiting.md) — Inside the event processing loop after the run loop wakes up, but before processing the event that woke it up. This activity occurs only if the run loop did in fact go to sleep during the current loop.
- [`exit`](cfrunloopactivity/exit.md) — The exit of the run loop, after exiting the event processing loop. This activity occurs once for each call to [`CFRunLoopRun()`](cfrunlooprun().md) and [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md).
- [`allActivities`](cfrunloopactivity/allactivities.md) — A combination of all the preceding stages.

### Initializers

- [`init(rawValue:)`](cfrunloopactivity/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
