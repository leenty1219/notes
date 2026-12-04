---
title: "sleep(until:)"
path: /documentation/foundation/thread/sleep(until:)
url: https://developer.apple.com/documentation/foundation/thread/sleep(until:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sleep(until:)

*Type Method*

Blocks the current thread until the time specified.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func sleep(until date: Date)
```

## Parameters

- `date`: The time at which to resume processing.

## Discussion

No run loop processing occurs while the thread is blocked.

## See Also

### Related Documentation

- [`current`](current.md) — Returns the thread object representing the current thread of execution.

### Stopping a Thread

- [`sleep(forTimeInterval:)`](sleep(fortimeinterval_)~10d500.md) — Sleeps the thread for a given time interval.
- [`exit()`](exit().md) — Terminates the current thread.
- [`cancel()`](cancel().md) — Changes the cancelled state of the receiver to indicate that it should exit.
