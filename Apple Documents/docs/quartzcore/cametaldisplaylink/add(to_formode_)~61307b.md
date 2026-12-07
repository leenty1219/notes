---
title: "add(to:forMode:)"
path: /documentation/quartzcore/cametaldisplaylink/add(to:formode:)
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/add(to:formode:)
kind: method
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# add(to:forMode:)

*Instance Method*

Registers the display link with a run loop.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
func add(to runloop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `runloop`: A run loop instance the method associates with the display link.
- `mode`: A run loop mode for the display link.

## Discussion

You can associate the display link with any of the [`RunLoop`](../../foundation/runloop.md) modes, multiple input modes, or a custom mode. When the run loop is in `mode`, the display link notifies its delegate when the system prepares the next frame.

You can remove the display link from a run loop by calling [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md), or from all run loops with [`invalidate()`](invalidate().md).
