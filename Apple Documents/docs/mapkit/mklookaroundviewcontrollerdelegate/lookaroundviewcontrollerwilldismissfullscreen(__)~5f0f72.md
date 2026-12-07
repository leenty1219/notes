---
title: "lookAroundViewControllerWillDismissFullScreen(_:)"
path: /documentation/mapkit/mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwilldismissfullscreen(_:)
url: https://developer.apple.com/documentation/mapkit/mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwilldismissfullscreen(_:)
kind: method
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# lookAroundViewControllerWillDismissFullScreen(_:)

*Instance Method*

Tells the delegate when the view controller is about to exit full-screen mode.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
optional func lookAroundViewControllerWillDismissFullScreen(_ viewController: MKLookAroundViewController)
```

## Parameters

- `viewController`: The [`MKLookAroundViewController`](../mklookaroundviewcontroller.md).

## See Also

### Entering and exiting full-screen modes

- [`lookAroundViewControllerWillPresentFullScreen(_:)`](lookaroundviewcontrollerwillpresentfullscreen(__)~31e3bc.md) — Tells the delegate when the view controller is about to enter full-screen mode.
- [`lookAroundViewControllerDidPresentFullScreen(_:)`](lookaroundviewcontrollerdidpresentfullscreen(__)~b196db.md) — Tells the delegate when the view controller enters full-screen mode.
- [`lookAroundViewControllerDidDismissFullScreen(_:)`](lookaroundviewcontrollerdiddismissfullscreen(__)~14b7e8.md) — Tells the delegate when the view controller exits full-screen mode.
