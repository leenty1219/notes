---
title: "CLMonitor.BeaconIdentityCondition"
path: /documentation/corelocation/clmonitor-2r51v/beaconidentitycondition
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/beaconidentitycondition
kind: struct
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, macOS 14.0+"
---

# CLMonitor.BeaconIdentityCondition

*Structure*

A condition that describes the characteristics of a beacon.

**Availability:** iOS 17.0+, iPadOS 17.0+, macOS 14.0+

```swift
struct BeaconIdentityCondition
```

## Overview

Use `CLMonitor.BeaconIdentityCondition` to observe events from beacons based on any combination on their UUID, major, or minor characteristics.

## Topics

### Creating a beacon identity condition

- [`init(uuid:)`](beaconidentitycondition/init(uuid_)~4d8bf2.md) — Creates a beacon identity condition with the UUID characteristic only, and wildcard values for the major and minor characteristics.
- [`init(uuid:major:)`](beaconidentitycondition/init(uuid_major_)~31b3c9.md) — Creates a beacon identity condition with UUID and major characteristics, and a wildcard for the minor characteristic.
- [`init(uuid:major:minor:)`](beaconidentitycondition/init(uuid_major_minor_)~57d3de.md) — Creates a beacon identity condition with UUID, and major and minor characteristics.

### Instance Properties

- [`major`](beaconidentitycondition/major.md)
- [`minor`](beaconidentitycondition/minor.md)
- [`uuid`](beaconidentitycondition/uuid.md)

## Relationships

### Conforms To

- [`CLCondition`](../clcondition-swift.protocol.md) — The abstract base class for all other monitor conditions.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitor conditions

- [`CLMonitor.CircularGeographicCondition`](circulargeographiccondition.md) — A condition that describes a circular geographic area that a center point and radius define.
