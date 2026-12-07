---
title: "stoppedHandler"
path: /documentation/corehaptics/chhapticengine/stoppedhandler-swift.property
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/stoppedhandler-swift.property
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# stoppedHandler

*Instance Property*

A closure the haptic engine calls when it stops due to external causes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var stoppedHandler: CHHapticEngine.StoppedHandler { get set }
```

## Mentioned in

- [Preparing your app to play haptics](../preparing-your-app-to-play-haptics.md)

## Discussion

External causes that can cause the system to call this closure include audio session interruptions, app suspensions, or system errors. Calling [`stop(completionHandler:)`](stop(completionhandler_)~d5091a.md) doesn’t invoke this callback.

Callbacks to this closure don’t occur on the main thread, so handle them in a thread-safe manner.

## See Also

### Handling Haptic Engine Stoppages

- [`CHHapticEngine.StoppedHandler`](stoppedhandler-swift.typealias.md) — A typealias for the block that the haptic engine calls after it stops due to an external cause.
- [`CHHapticEngine.StoppedReason`](stoppedreason.md) — The enumeration of reasons the haptic engine stopped running.
