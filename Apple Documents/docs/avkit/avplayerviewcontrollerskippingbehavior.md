---
title: "AVPlayerViewControllerSkippingBehavior"
path: /documentation/avkit/avplayerviewcontrollerskippingbehavior
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerskippingbehavior
kind: enum
module: AVKit
platforms: "tvOS 10.0+"
---

# AVPlayerViewControllerSkippingBehavior

*Enumeration*

Constants that represent the player view controller’s skipping behavior.

**Availability:** tvOS 10.0+

```swift
enum AVPlayerViewControllerSkippingBehavior
```

## Topics

### Creating a skipping behavior

- [`init(rawValue:)`](avplayerviewcontrollerskippingbehavior/init(rawvalue_)~856649.md)

### Skipping behaviors

- [`AVPlayerViewControllerSkippingBehavior.default`](avplayerviewcontrollerskippingbehavior/default.md) — The default skipping behavior, which is to skip forward or backward in 10-second intervals.
- [`AVPlayerViewControllerSkippingBehavior.skipItem`](avplayerviewcontrollerskippingbehavior/skipitem.md) — Skipping behavior that specifies skipping to the next or previous item in the player’s playlist.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring skipping behavior

- [`isSkipForwardEnabled`](avplayerviewcontroller/isskipforwardenabled.md) — A Boolean value that indicates whether forward-skipping is available.
- [`isSkipBackwardEnabled`](avplayerviewcontroller/isskipbackwardenabled.md) — A Boolean value that indicates whether backward-skipping is available.
- [`skippingBehavior`](avplayerviewcontroller/skippingbehavior.md) — The behavior that skipping gestures perform.
