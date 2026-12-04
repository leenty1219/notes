---
title: "AVPlayerViewControllerAnimationCoordinator"
path: /documentation/avkit/avplayerviewcontrolleranimationcoordinator
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrolleranimationcoordinator
kind: protocol
module: AVKit
platforms: "tvOS 11.0+"
---

# AVPlayerViewControllerAnimationCoordinator

*Protocol*

A protocol that defines the methods to implement to synchronize animations with playback controls’ visibility animation.

**Availability:** tvOS 11.0+

```swift
protocol AVPlayerViewControllerAnimationCoordinator : NSObjectProtocol
```

## Topics

### Coordinating animations

- [`addCoordinatedAnimations(_:completion:)`](avplayerviewcontrolleranimationcoordinator/addcoordinatedanimations(__completion_)~3bc2f8.md) — Adds animations to perform alongside the playback controls’ visibility animation.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Responding to transport bar changes

- [`playerViewController(_:willTransitionToVisibilityOfTransportBar:with:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__willtransitiontovisibilityoftransportbar_with_)~639b06.md) — Tells the delegate when the transport bar’s visibility is about to change.
