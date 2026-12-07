---
title: "CFWriteStreamUnscheduleFromRunLoop(_:_:_:)"
path: /documentation/corefoundation/cfwritestreamunschedulefromrunloop(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamunschedulefromrunloop(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamUnscheduleFromRunLoop(_:_:_:)

*Function*

Removes a stream from a particular run loop.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamUnscheduleFromRunLoop(_ stream: CFWriteStream!, _ runLoop: CFRunLoop!, _ runLoopMode: CFRunLoopMode!)
```

## Parameters

- `stream`: The stream to remove.
- `runLoop`: The run loop from which to remove `stream`.
- `runLoopMode`: The run loop mode of `runLoop` from which to remove `stream`.

## See Also

### Scheduling a Write Stream

- [`CFWriteStreamScheduleWithRunLoop(_:_:_:)`](cfwritestreamschedulewithrunloop(______)~b820fe.md) — Schedules a stream into a run loop.
