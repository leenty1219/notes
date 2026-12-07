---
title: "HKWorkoutZoneConfiguration.Source"
path: /documentation/healthkit/hkworkoutzoneconfiguration/source-swift.enum
url: https://developer.apple.com/documentation/healthkit/hkworkoutzoneconfiguration/source-swift.enum
kind: enum
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# HKWorkoutZoneConfiguration.Source

*Enumeration*

An enumeration that identifies the origin of the zone configuration.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum Source
```

## Topics

### Identifying the source

- [`HKWorkoutZoneConfiguration.Source.system`](source-swift.enum/system.md) — A case that indicates the system generated the zones automatically.
- [`HKWorkoutZoneConfiguration.Source.user`](source-swift.enum/user.md) — A case that indicates the person configured the zones manually in Health Settings.
- [`HKWorkoutZoneConfiguration.Source.app`](source-swift.enum/app.md) — A case that indicates an app provided the zones for a specific workout.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the configuration source

- [`source`](source-swift.property.md) — A property that identifies the origin of this zone configuration.
