---
title: "sleep(forTimeInterval:)"
path: /documentation/foundation/thread/sleep(fortimeinterval:)
url: https://developer.apple.com/documentation/foundation/thread/sleep(fortimeinterval:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sleep(forTimeInterval:)

*Type Method*

Sleeps the thread for a given time interval.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func sleep(forTimeInterval ti: TimeInterval)
```

## Parameters

- `ti`: The duration of the sleep.

## Discussion

No run loop processing occurs while the thread is blocked.

## See Also

### Stopping a Thread

- [`sleep(until:)`](sleep(until_)~c8fcce.md) — Blocks the current thread until the time specified.
- [`exit()`](exit().md) — Terminates the current thread.
- [`cancel()`](cancel().md) — Changes the cancelled state of the receiver to indicate that it should exit.
