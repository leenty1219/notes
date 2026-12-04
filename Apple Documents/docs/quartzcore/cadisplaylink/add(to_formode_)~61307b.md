---
title: "add(to:forMode:)"
path: /documentation/quartzcore/cadisplaylink/add(to:formode:)
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink/add(to:formode:)
kind: method
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+"
---

# add(to:forMode:)

*Instance Method*

Registers the display link with a run loop.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+

```swift
func add(to runloop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runloop`: The run loop to associate with the display link.
- `mode`: The mode in which to add the display link to the run loop.

## Discussion

You can associate a display link with multiple input modes. While the run loop is executing in a mode you specify, the display link notifies the target when the system requires new frames.

You can specify a custom mode or use one of the modes listed in [`RunLoop`](../../foundation/runloop.md).

The run loop retains the display link. To remove the display link from all run loops, call [`invalidate()`](invalidate().md).

## See Also

### Scheduling a Display Link to Send Notifications

- [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) — Removes the display link from the run loop for the given mode.
- [`invalidate()`](invalidate().md) — Removes the display link from all run loop modes.
