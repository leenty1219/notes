---
title: "remove(from:forMode:)"
path: /documentation/foundation/nsmachport/remove(from:formode:)
url: https://developer.apple.com/documentation/foundation/nsmachport/remove(from:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(from:forMode:)

*Instance Method*

Removes the receiver from the run loop mode `mode` of `runLoop`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(from runLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runLoop`: The run loop from which to remove the receiver.
- `mode`: The run loop mode from which to remove the receiver.

## Discussion

When the receiver is removed, the run loop stops monitoring the Mach port for incoming messages.

## See Also

### Scheduling the Port on a Run Loop

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — Schedules the receiver into the run loop mode `mode` of `runLoop`.
