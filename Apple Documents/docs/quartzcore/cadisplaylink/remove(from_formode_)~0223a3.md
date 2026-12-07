---
title: "remove(from:forMode:)"
path: /documentation/quartzcore/cadisplaylink/remove(from:formode:)
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink/remove(from:formode:)
kind: method
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+"
---

# remove(from:forMode:)

*Instance Method*

Removes the display link from the run loop for the given mode.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+

```swift
func remove(from runloop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runloop`: The run loop you associate with the display link.
- `mode`: The run loop mode in which the display link is running.

## Discussion

The run loop releases the display link if it’s no longer associated with any run modes.

## See Also

### Scheduling a Display Link to Send Notifications

- [`add(to:forMode:)`](add(to_formode_)~61307b.md) — Registers the display link with a run loop.
- [`invalidate()`](invalidate().md) — Removes the display link from all run loop modes.
