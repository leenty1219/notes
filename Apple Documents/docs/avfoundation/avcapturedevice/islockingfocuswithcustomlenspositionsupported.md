---
title: "isLockingFocusWithCustomLensPositionSupported"
path: /documentation/avfoundation/avcapturedevice/islockingfocuswithcustomlenspositionsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/islockingfocuswithcustomlenspositionsupported
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLockingFocusWithCustomLensPositionSupported

*Instance Property*

A Boolean value that indicates whether the device supports locking focus to a specific lens position.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLockingFocusWithCustomLensPositionSupported: Bool { get }
```

## Discussion

If this property’s value is [`false`](../../swift/false.md), calling the [`setFocusModeLocked(lensPosition:completionHandler:)`](setfocusmodelocked(lensposition_completionhandler_)~5e1c5a.md) method with a lens position value other than [`currentLensPosition`](currentlensposition.md) raises an exception.

## See Also

### Setting focus manually

- [`lensPosition`](lensposition.md) — The current focus position of the lens.
- [`currentLensPosition`](currentlensposition.md) — A constant that represents the current lens position.
- [`setFocusModeLocked(lensPosition:completionHandler:)`](setfocusmodelocked(lensposition_completionhandler_)~5e1c5a.md) — Locks the lens position at the specified value, and sets the focus mode to a locked state.
