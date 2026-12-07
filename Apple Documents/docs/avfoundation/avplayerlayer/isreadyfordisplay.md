---
title: "isReadyForDisplay"
path: /documentation/avfoundation/avplayerlayer/isreadyfordisplay
url: https://developer.apple.com/documentation/avfoundation/avplayerlayer/isreadyfordisplay
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# isReadyForDisplay

*Instance Property*

A Boolean value that indicates whether the first video frame of the player’s current item is ready for display.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var isReadyForDisplay: Bool { get }
```

## Discussion

Use this property to determine when to show or animate a player layer into view. You can display a player layer while this property value is [`false`](../../swift/false.md), but the layer doesn’t present any content until the value becomes [`true`](../../swift/true.md).

This property remains [`false`](../../swift/false.md) for a player when its [`currentItem`](../avplayer/currentitem.md) contains no enabled video tracks.

This property is key-value observable.
