---
title: "MKDirectionsTransportType"
path: /documentation/mapkit/mkdirectionstransporttype
url: https://developer.apple.com/documentation/mapkit/mkdirectionstransporttype
kind: struct
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKDirectionsTransportType

*Structure*

Constants that specify the type of conveyance to use.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
struct MKDirectionsTransportType
```

## Topics

### Transport types

- [`any`](mkdirectionstransporttype/any.md) — Directions suitable for any transportation option.
- [`automobile`](mkdirectionstransporttype/automobile.md) — Directions suitable for use while driving.
- [`cycling`](mkdirectionstransporttype/cycling.md) — Directions suitable for use while cycling.
- [`transit`](mkdirectionstransporttype/transit.md) — Directions suitable for public transportation.
- [`walking`](mkdirectionstransporttype/walking.md) — Directions suitable for a pedestrian.

### Creating direction transport types

- [`init(rawValue:)`](mkdirectionstransporttype/init(rawvalue_)~856649.md) — Creates a direction transport type using a raw unsigned integer value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
