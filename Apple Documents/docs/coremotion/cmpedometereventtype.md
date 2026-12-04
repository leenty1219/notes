---
title: "CMPedometerEventType"
path: /documentation/coremotion/cmpedometereventtype
url: https://developer.apple.com/documentation/coremotion/cmpedometereventtype
kind: enum
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 3.0+"
---

# CMPedometerEventType

*Enumeration*

Constants indicating the change that occurred to the user’s pedestrian activity.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 3.0+

```swift
enum CMPedometerEventType
```

## Topics

### Enumeration Cases

- [`CMPedometerEventType.pause`](cmpedometereventtype/pause.md) — The user’s pedestrian activity stopped.
- [`CMPedometerEventType.resume`](cmpedometereventtype/resume.md) — The user’s pedestrian activity resumed.

### Initializers

- [`init(rawValue:)`](cmpedometereventtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Pedometer Data

- [`date`](cmpedometerevent/date.md) — The date on which the pedometer event was recorded.
- [`type`](cmpedometerevent/type.md) — The type of change that occurred.
