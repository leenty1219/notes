---
title: "invalidate()"
path: /documentation/quartzcore/cadisplaylink/invalidate()
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink/invalidate()
kind: method
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+"
---

# invalidate()

*Instance Method*

Removes the display link from all run loop modes.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+

```swift
func invalidate()
```

## Discussion

When you remove the display link from all run loop mode, the system releases it. The display link also releases the target.

This method is thread safe, so you can call it from a thread separate to the one in which the display link runs.

## See Also

### Scheduling a Display Link to Send Notifications

- [`add(to:forMode:)`](add(to_formode_)~61307b.md) — Registers the display link with a run loop.
- [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) — Removes the display link from the run loop for the given mode.
