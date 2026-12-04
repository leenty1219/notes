---
title: "lookAroundViewControllerWillPresentFullScreen(_:)"
path: /documentation/mapkit/mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwillpresentfullscreen(_:)
url: https://developer.apple.com/documentation/mapkit/mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwillpresentfullscreen(_:)
kind: method
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# lookAroundViewControllerWillPresentFullScreen(_:)

*Instance Method*

Tells the delegate when the view controller is about to enter full-screen mode.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
optional func lookAroundViewControllerWillPresentFullScreen(_ viewController: MKLookAroundViewController)
```

## Parameters

- `viewController`: The [`MKLookAroundViewController`](../mklookaroundviewcontroller.md).

## See Also

### Entering and exiting full-screen modes

- [`lookAroundViewControllerDidPresentFullScreen(_:)`](lookaroundviewcontrollerdidpresentfullscreen(__)~b196db.md) — Tells the delegate when the view controller enters full-screen mode.
- [`lookAroundViewControllerWillDismissFullScreen(_:)`](lookaroundviewcontrollerwilldismissfullscreen(__)~5f0f72.md) — Tells the delegate when the view controller is about to exit full-screen mode.
- [`lookAroundViewControllerDidDismissFullScreen(_:)`](lookaroundviewcontrollerdiddismissfullscreen(__)~14b7e8.md) — Tells the delegate when the view controller exits full-screen mode.
