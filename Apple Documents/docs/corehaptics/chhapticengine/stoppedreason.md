---
title: "CHHapticEngine.StoppedReason"
path: /documentation/corehaptics/chhapticengine/stoppedreason
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/stoppedreason
kind: enum
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.StoppedReason

*Enumeration*

The enumeration of reasons the haptic engine stopped running.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
enum StoppedReason
```

## Topics

### Stopped Reasons

- [`CHHapticEngine.StoppedReason.audioSessionInterrupt`](stoppedreason/audiosessioninterrupt.md) — The system interrupted the audio session.
- [`CHHapticEngine.StoppedReason.applicationSuspended`](stoppedreason/applicationsuspended.md) — The system suspended your app.
- [`CHHapticEngine.StoppedReason.engineDestroyed`](stoppedreason/enginedestroyed.md) — The system destroyed the engine.
- [`CHHapticEngine.StoppedReason.gameControllerDisconnect`](stoppedreason/gamecontrollerdisconnect.md) — The engine stopped because the associated game controller disconnected from the device.
- [`CHHapticEngine.StoppedReason.idleTimeout`](stoppedreason/idletimeout.md) — The engine shut down because you’ve enabled automatic shutdown, and the engine reached its idle timeout.
- [`CHHapticEngine.StoppedReason.notifyWhenFinished`](stoppedreason/notifywhenfinished.md) — You’ve asked the system to notify you when it shuts down the engine.
- [`CHHapticEngine.StoppedReason.systemError`](stoppedreason/systemerror.md) — A system error stopped the engine.

### Initializers

- [`init(rawValue:)`](stoppedreason/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling Haptic Engine Stoppages

- [`stoppedHandler`](stoppedhandler-swift.property.md) — A closure the haptic engine calls when it stops due to external causes.
- [`CHHapticEngine.StoppedHandler`](stoppedhandler-swift.typealias.md) — A typealias for the block that the haptic engine calls after it stops due to an external cause.
