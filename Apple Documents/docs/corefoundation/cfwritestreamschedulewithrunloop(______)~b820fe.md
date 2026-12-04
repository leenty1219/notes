---
title: "CFWriteStreamScheduleWithRunLoop(_:_:_:)"
path: /documentation/corefoundation/cfwritestreamschedulewithrunloop(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamschedulewithrunloop(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamScheduleWithRunLoop(_:_:_:)

*Function*

Schedules a stream into a run loop.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamScheduleWithRunLoop(_ stream: CFWriteStream!, _ runLoop: CFRunLoop!, _ runLoopMode: CFRunLoopMode!)
```

## Parameters

- `stream`: The stream to schedule.
- `runLoop`: The run loop in which to schedule `stream`.
- `runLoopMode`: The run loop mode of `runLoop` in which to schedule `stream`.

## Discussion

After scheduling `stream` into a run loop, its client (set with [`CFWriteStreamSetClient(_:_:_:_:)`](cfwritestreamsetclient(________)~8dff37.md)) is notified when various events happen with the stream, such as when it finishes opening, when it can accept new bytes, and when an error occurs. A stream can be scheduled into multiple run loops and run loop modes. Use [`CFWriteStreamUnscheduleFromRunLoop(_:_:_:)`](cfwritestreamunschedulefromrunloop(______)~5efd72.md) to later remove `stream` from the run loop.

## See Also

### Scheduling a Write Stream

- [`CFWriteStreamUnscheduleFromRunLoop(_:_:_:)`](cfwritestreamunschedulefromrunloop(______)~5efd72.md) — Removes a stream from a particular run loop.
