---
title: "AVCaptureReactionType"
path: /documentation/avfoundation/avcapturereactiontype
url: https://developer.apple.com/documentation/avfoundation/avcapturereactiontype
kind: struct
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCaptureReactionType

*Structure*

Constants that indicate the type of reaction that an effect can perform.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
struct AVCaptureReactionType
```

## Topics

### Reaction types

- [`balloons`](avcapturereactiontype/balloons.md) — A reaction that displays balloons rising through the scene.
- [`confetti`](avcapturereactiontype/confetti.md) — A reaction that displays festive spots of color falling through the scene.
- [`fireworks`](avcapturereactiontype/fireworks.md) — A reaction that displays fireworks bursting in the background.
- [`heart`](avcapturereactiontype/heart.md) — A reaction that displays one or more heart symbols.
- [`lasers`](avcapturereactiontype/lasers.md) — A reaction that displays a bright laser show projecting into the scene.
- [`rain`](avcapturereactiontype/rain.md) — A reaction that displays a dark and stormy night.
- [`thumbsUp`](avcapturereactiontype/thumbsup.md) — A reaction that displays a thumbs-up symbol.
- [`thumbsDown`](avcapturereactiontype/thumbsdown.md) — A reaction that displays a thumbs-down symbol.

### Accessing the system image name

- [`systemImageName`](avcapturereactiontype/systemimagename.md) — Returns the name of a system image that displays the recommended iconography for a specified reaction type.

### Initializers

- [`init(rawValue:)`](avcapturereactiontype/init(rawvalue_)~856649.md) — Creates a reaction type with a string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the effect state

- [`reactionType`](avcapturereactioneffectstate/reactiontype.md) — The type of reaction.
- [`startTime`](avcapturereactioneffectstate/starttime.md) — The presentation time of the first frame where the system renders the effect.
- [`endTime`](avcapturereactioneffectstate/endtime.md) — The presentation time of the first frame following the end of a reaction effect.
