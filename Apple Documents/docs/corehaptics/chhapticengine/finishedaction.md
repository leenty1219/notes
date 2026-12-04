---
title: "CHHapticEngine.FinishedAction"
path: /documentation/corehaptics/chhapticengine/finishedaction
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/finishedaction
kind: enum
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.FinishedAction

*Enumeration*

Possible actions to take after the haptic engine finishes execution.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
enum FinishedAction
```

## Topics

### Finished Actions

- [`CHHapticEngine.FinishedAction.leaveEngineRunning`](finishedaction/leaveenginerunning.md) — Keeps the engine running after it finishes playing all haptic patterns.
- [`CHHapticEngine.FinishedAction.stopEngine`](finishedaction/stopengine.md) — Stops the engine after it finishes playing all haptic patterns.

### Initializers

- [`init(rawValue:)`](finishedaction/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring Finished Playback

- [`notifyWhenPlayersFinished(finishedHandler:)`](notifywhenplayersfinished(finishedhandler_)~0f0fc3.md) — Notifies you when all haptic pattern players have finished playing their haptic patterns.
- [`CHHapticEngine.FinishedHandler`](finishedhandler.md) — A type alias for a completion handler to execute after finishing haptic playback.
