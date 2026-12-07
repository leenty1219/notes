---
title: "CMWaterSubmersionEvent.State"
path: /documentation/coremotion/cmwatersubmersionevent/state-swift.enum
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionevent/state-swift.enum
kind: enum
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+"
---

# CMWaterSubmersionEvent.State

*Enumeration*

The device’s submersion state.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum State
```

## Topics

### Submersion states

- [`CMWaterSubmersionEvent.State.notSubmerged`](state-swift.enum/notsubmerged.md) — The device isn’t submerged in water.
- [`CMWaterSubmersionEvent.State.submerged`](state-swift.enum/submerged.md) — The device is submerged in water.
- [`CMWaterSubmersionEvent.State.unknown`](state-swift.enum/unknown.md) — The submersion state is unknown.

### Initializers

- [`init(rawValue:)`](state-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing event data

- [`date`](date.md) — The time and date of the event.
- [`state`](state-swift.property.md) — The new submersion state.
