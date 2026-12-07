---
title: "AVAudioSession.Orientation"
path: /documentation/avfaudio/avaudiosession/orientation
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/orientation
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.Orientation

*Structure*

Constants that indicate the directions in which a data source can point, relative to the device’s natural orientation.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct Orientation
```

## Topics

### Creating an orientation

- [`init(rawValue:)`](orientation/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard orientations

- [`top`](orientation/top.md) — A data source that points upward.
- [`bottom`](orientation/bottom.md) — A data source that points downward.
- [`front`](orientation/front.md) — A data source that points outward from the front of the device, toward the user.
- [`back`](orientation/back.md) — A data source that points outward from the back of the device, away from the user.
- [`left`](orientation/left.md) — A data source that points outward to the left of the device, away from the user.
- [`right`](orientation/right.md) — A data source that points outward to the right of the device, away from the user.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Retrieving the data source orientation

- [`orientation`](../avaudiosessiondatasourcedescription/orientation.md) — The orientation of the data source relative to the device’s natural orientation.
