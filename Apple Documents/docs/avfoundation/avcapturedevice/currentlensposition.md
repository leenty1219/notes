---
title: "currentLensPosition"
path: /documentation/avfoundation/avcapturedevice/currentlensposition
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/currentlensposition
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# currentLensPosition

*Type Property*

A constant that represents the current lens position.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class let currentLensPosition: Float
```

## Discussion

Pass this value to the [`setFocusModeLocked(lensPosition:completionHandler:)`](setfocusmodelocked(lensposition_completionhandler_)~5e1c5a.md) method to lock focus without changing the current lens position.

## See Also

### Setting focus manually

- [`isLockingFocusWithCustomLensPositionSupported`](islockingfocuswithcustomlenspositionsupported.md) — A Boolean value that indicates whether the device supports locking focus to a specific lens position.
- [`lensPosition`](lensposition.md) — The current focus position of the lens.
- [`setFocusModeLocked(lensPosition:completionHandler:)`](setfocusmodelocked(lensposition_completionhandler_)~5e1c5a.md) — Locks the lens position at the specified value, and sets the focus mode to a locked state.
