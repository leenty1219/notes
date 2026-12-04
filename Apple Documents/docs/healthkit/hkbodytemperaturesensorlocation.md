---
title: "HKBodyTemperatureSensorLocation"
path: /documentation/healthkit/hkbodytemperaturesensorlocation
url: https://developer.apple.com/documentation/healthkit/hkbodytemperaturesensorlocation
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKBodyTemperatureSensorLocation

*Enumeration*

Constants that indicate where on the body a temperature reading was taken.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKBodyTemperatureSensorLocation
```

## Topics

### Locations

- [`HKBodyTemperatureSensorLocation.other`](hkbodytemperaturesensorlocation/other.md) — The temperature was taken at a location that is not otherwise in this list.
- [`HKBodyTemperatureSensorLocation.armpit`](hkbodytemperaturesensorlocation/armpit.md) — The temperature was taken in the armpit.
- [`HKBodyTemperatureSensorLocation.body`](hkbodytemperaturesensorlocation/body.md) — The temperature was taken on the body.
- [`HKBodyTemperatureSensorLocation.ear`](hkbodytemperaturesensorlocation/ear.md) — The temperature was taken in the ear.
- [`HKBodyTemperatureSensorLocation.finger`](hkbodytemperaturesensorlocation/finger.md) — The temperature was taken at the finger.
- [`HKBodyTemperatureSensorLocation.gastroIntestinal`](hkbodytemperaturesensorlocation/gastrointestinal.md) — The temperature was taken inside the gastrointestinal tract.
- [`HKBodyTemperatureSensorLocation.mouth`](hkbodytemperaturesensorlocation/mouth.md) — The temperature was taken in the mouth.
- [`HKBodyTemperatureSensorLocation.rectum`](hkbodytemperaturesensorlocation/rectum.md) — The temperature was taken in the rectum.
- [`HKBodyTemperatureSensorLocation.toe`](hkbodytemperaturesensorlocation/toe.md) — The temperature was taken at the toe.
- [`HKBodyTemperatureSensorLocation.earDrum`](hkbodytemperaturesensorlocation/eardrum.md) — The temperature was taken on the eardrum.
- [`HKBodyTemperatureSensorLocation.temporalArtery`](hkbodytemperaturesensorlocation/temporalartery.md) — The temperature was taken at the temporal artery.
- [`HKBodyTemperatureSensorLocation.forehead`](hkbodytemperaturesensorlocation/forehead.md) — The temperature was taken on the forehead.

### Initializers

- [`init(rawValue:)`](hkbodytemperaturesensorlocation/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
