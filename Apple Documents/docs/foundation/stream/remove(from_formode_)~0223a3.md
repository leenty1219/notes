---
title: "remove(from:forMode:)"
path: /documentation/foundation/stream/remove(from:formode:)
url: https://developer.apple.com/documentation/foundation/stream/remove(from:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(from:forMode:)

*Instance Method*

Removes the receiver from a given run loop running in a given mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(from aRunLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `aRunLoop`: The run loop on which the receiver was scheduled.
- `mode`: The mode for the run loop.

## See Also

### Managing Run Loops

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — Schedules the receiver on a given run loop in a given mode.
