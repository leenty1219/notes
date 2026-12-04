---
title: "schedule(in:forMode:)"
path: /documentation/foundation/nsmachport/schedule(in:formode:)
url: https://developer.apple.com/documentation/foundation/nsmachport/schedule(in:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# schedule(in:forMode:)

*Instance Method*

Schedules the receiver into the run loop mode `mode` of `runLoop`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func schedule(in runLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runLoop`: The run loop to which to add the receiver.
- `mode`: The run loop mode in which to add the receiver.

## Discussion

When the receiver is scheduled, the run loop monitors the mach port for incoming messages and, when a message arrives, invokes the delegate method [`handleMachMessage(_:)`](../nsmachportdelegate/handlemachmessage(__)~bbd615.md).

## See Also

### Scheduling the Port on a Run Loop

- [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) — Removes the receiver from the run loop mode `mode` of `runLoop`.
