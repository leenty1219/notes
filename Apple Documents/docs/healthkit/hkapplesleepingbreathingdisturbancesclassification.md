---
title: "HKAppleSleepingBreathingDisturbancesClassification"
path: /documentation/healthkit/hkapplesleepingbreathingdisturbancesclassification
url: https://developer.apple.com/documentation/healthkit/hkapplesleepingbreathingdisturbancesclassification
kind: enum
module: HealthKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# HKAppleSleepingBreathingDisturbancesClassification

*Enumeration*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum HKAppleSleepingBreathingDisturbancesClassification
```

## Topics

### Enumeration Cases

- [`HKAppleSleepingBreathingDisturbancesClassification.elevated`](hkapplesleepingbreathingdisturbancesclassification/elevated.md)
- [`HKAppleSleepingBreathingDisturbancesClassification.notElevated`](hkapplesleepingbreathingdisturbancesclassification/notelevated.md)

### Instance Properties

- [`minimum`](hkapplesleepingbreathingdisturbancesclassification/minimum.md)

### Initializers

- [`init(classifying:)`](hkapplesleepingbreathingdisturbancesclassification/init(classifying_)~91a0fa.md)
- [`init(rawValue:)`](hkapplesleepingbreathingdisturbancesclassification/init(rawvalue_)~856649.md)

### Default Implementations

- [CaseIterable Implementations](hkapplesleepingbreathingdisturbancesclassification/caseiterable-implementations.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Mindfulness and sleep

- [`mindfulSession`](hkcategorytypeidentifier/mindfulsession.md) — A category sample type for recording a mindful session.
- [`sleepAnalysis`](hkcategorytypeidentifier/sleepanalysis.md) — A category sample type for sleep analysis information.
- [`appleSleepingWristTemperature`](hkquantitytypeidentifier/applesleepingwristtemperature.md) — A quantity sample type that records the wrist temperature during sleep.
