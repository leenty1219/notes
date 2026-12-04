---
title: "outputMediaDataWillChange(_:)"
path: /documentation/avfoundation/avplayeritemoutputpulldelegate/outputmediadatawillchange(_:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemoutputpulldelegate/outputmediadatawillchange(_:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# outputMediaDataWillChange(_:)

*Instance Method*

Tells the delegate that new samples are about to arrive.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
optional func outputMediaDataWillChange(_ sender: AVPlayerItemOutput)
```

## Parameters

- `sender`: The output object that sent the message.

## Discussion

You can use this method to prepare for any new sample data. This method is called at some point after a call to your video output object’s `requestNotificationOfMediaDataChangeWithAdvanceInterval:` method.

## See Also

### Responding to pixel buffer changes

- [`outputSequenceWasFlushed(_:)`](outputsequencewasflushed(__)~f52873.md) — Tells the delegate that a new sample sequence is commencing.
