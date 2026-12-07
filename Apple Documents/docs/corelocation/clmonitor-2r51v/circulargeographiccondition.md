---
title: "CLMonitor.CircularGeographicCondition"
path: /documentation/corelocation/clmonitor-2r51v/circulargeographiccondition
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/circulargeographiccondition
kind: struct
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLMonitor.CircularGeographicCondition

*Structure*

A condition that describes a circular geographic area that a center point and radius define.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
struct CircularGeographicCondition
```

## Overview

Use `CLMonitor.CircularGeographicCondition` to monitor events that occur in a circular geographic condition that you describe.

## Topics

### Creating a circular geographic condition

- [`init(center:radius:)`](circulargeographiccondition/init(center_radius_)~78798a.md) — Creates a circular geographic condition with a center point and radius you specify.

### Condition characteristics

- [`center`](circulargeographiccondition/center.md) — The center point of the condition’s area.
- [`radius`](circulargeographiccondition/radius.md) — The radius of the condition’s area, in meters.

## Relationships

### Conforms To

- [`CLCondition`](../clcondition-swift.protocol.md) — The abstract base class for all other monitor conditions.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitor conditions

- [`CLMonitor.BeaconIdentityCondition`](beaconidentitycondition.md) — A condition that describes the characteristics of a beacon.
