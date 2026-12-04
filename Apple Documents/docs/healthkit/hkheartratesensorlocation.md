---
title: "HKHeartRateSensorLocation"
path: /documentation/healthkit/hkheartratesensorlocation
url: https://developer.apple.com/documentation/healthkit/hkheartratesensorlocation
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKHeartRateSensorLocation

*Enumeration*

Constants that indicate where on the body the heart rate sensor is located.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKHeartRateSensorLocation
```

## Topics

### Locations

- [`HKHeartRateSensorLocation.other`](hkheartratesensorlocation/other.md) — The heart rate sensor’s location is not otherwise on this list.
- [`HKHeartRateSensorLocation.chest`](hkheartratesensorlocation/chest.md) — The heart rate sensor is located on the user’s chest.
- [`HKHeartRateSensorLocation.wrist`](hkheartratesensorlocation/wrist.md) — The heart rate sensor is located on the user’s wrist.
- [`HKHeartRateSensorLocation.finger`](hkheartratesensorlocation/finger.md) — The heart rate sensor is located on the user’s finger.
- [`HKHeartRateSensorLocation.hand`](hkheartratesensorlocation/hand.md) — The heart rate sensor is located on the user’s hand.
- [`HKHeartRateSensorLocation.earLobe`](hkheartratesensorlocation/earlobe.md) — The heart rate sensor is located on the user’s earlobe.
- [`HKHeartRateSensorLocation.foot`](hkheartratesensorlocation/foot.md) — The heart rate sensor is located on the user’s foot.

### Initializers

- [`init(rawValue:)`](hkheartratesensorlocation/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
