---
title: "EnergyFormatter.Unit"
path: /documentation/foundation/energyformatter/unit
url: https://developer.apple.com/documentation/foundation/energyformatter/unit
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# EnergyFormatter.Unit

*Enumeration*

The units supported by the `NSEnergyFormatter` class.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Unit
```

## Topics

### Constants

- [`EnergyFormatter.Unit.joule`](unit/joule.md) — The joule unit.
- [`EnergyFormatter.Unit.kilojoule`](unit/kilojoule.md) — The kilojoule unit.
- [`EnergyFormatter.Unit.calorie`](unit/calorie.md) — The calorie unit. This unit is often used in chemistry. It is abbreviated as “cal.”
- [`EnergyFormatter.Unit.kilocalorie`](unit/kilocalorie.md) — The kilocalorie unit. This unit is used for food calories in some locales. In general, it is abbreviated as “kcal.” However, it may be abbreviated as “C” when used to represent food calories.

### Initializers

- [`init(rawValue:)`](unit/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
