---
title: "MKLookAroundViewControllerDelegate"
path: /documentation/mapkit/mklookaroundviewcontrollerdelegate
url: https://developer.apple.com/documentation/mapkit/mklookaroundviewcontrollerdelegate
kind: protocol
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# MKLookAroundViewControllerDelegate

*Protocol*

Methods you implement to respond to changes in the LookAround view controller.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
protocol MKLookAroundViewControllerDelegate : NSObjectProtocol
```

## Topics

### Responding to scene changes

- [`lookAroundViewControllerWillUpdateScene(_:)`](mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwillupdatescene(__)~ea932e.md) — Tells the delegate that the scene is about to update.
- [`lookAroundViewControllerDidUpdateScene(_:)`](mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerdidupdatescene(__)~d174c1.md) — Tells the delegate that the scene updated.

### Entering and exiting full-screen modes

- [`lookAroundViewControllerWillPresentFullScreen(_:)`](mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwillpresentfullscreen(__)~31e3bc.md) — Tells the delegate when the view controller is about to enter full-screen mode.
- [`lookAroundViewControllerDidPresentFullScreen(_:)`](mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerdidpresentfullscreen(__)~b196db.md) — Tells the delegate when the view controller enters full-screen mode.
- [`lookAroundViewControllerWillDismissFullScreen(_:)`](mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerwilldismissfullscreen(__)~5f0f72.md) — Tells the delegate when the view controller is about to exit full-screen mode.
- [`lookAroundViewControllerDidDismissFullScreen(_:)`](mklookaroundviewcontrollerdelegate/lookaroundviewcontrollerdiddismissfullscreen(__)~14b7e8.md) — Tells the delegate when the view controller exits full-screen mode.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Interacting with the controller

- [`delegate`](mklookaroundviewcontroller/delegate.md) — An object you provide to receive events related to the user’s interaction with the LookAround view controller.
