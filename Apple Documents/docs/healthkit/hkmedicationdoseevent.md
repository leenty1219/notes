---
title: "HKMedicationDoseEvent"
path: /documentation/healthkit/hkmedicationdoseevent
url: https://developer.apple.com/documentation/healthkit/hkmedicationdoseevent
kind: class
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKMedicationDoseEvent

*Class*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class HKMedicationDoseEvent
```

## Topics

### Instance Properties

- [`doseQuantity`](hkmedicationdoseevent/dosequantity-4cb5m.md) — The quantity of the medication taken.
- [`logStatus`](hkmedicationdoseevent/logstatus-swift.property.md) — The log status the system assigns to this dose event.
- [`medicationConceptIdentifier`](hkmedicationdoseevent/medicationconceptidentifier.md) — The identifier of the medication concept the system associates with this dose event.
- [`medicationDoseEventType`](hkmedicationdoseevent/medicationdoseeventtype.md) — The data type that identified the samples that store medication dose event data.
- [`scheduleType`](hkmedicationdoseevent/scheduletype-swift.property.md) — The scheduling context for this logged dose event.
- [`scheduledDate`](hkmedicationdoseevent/scheduleddate.md) — The date and time the person takes the medication, if scheduled.
- [`scheduledDoseQuantity`](hkmedicationdoseevent/scheduleddosequantity-477ge.md) — The quantity of the medication scheduled to be taken.
- [`unit`](hkmedicationdoseevent/unit.md) — The unit that the system associates with the medication when the person logs the dose.

### Enumerations

- [`HKMedicationDoseEvent.LogStatus`](hkmedicationdoseevent/logstatus-swift.enum.md) — The statuses the system assigns to a logged medication dose event.
- [`HKMedicationDoseEvent.ScheduleType`](hkmedicationdoseevent/scheduletype-swift.enum.md) — The kind of schedule the system associates with a logged medication dose event.

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Medication queries

- [`HKClinicalCoding`](hkclinicalcoding.md) — A clinical coding that represents a medical concept using a standardized coding system.
- [`HKHealthConceptIdentifier`](hkhealthconceptidentifier.md) — A unique identifier for a specific health concept within a domain.
- [`HKMedicationConcept`](hkmedicationconcept.md) — An object that describes a specific medication concept.
- [`HKMedicationDoseEventType`](hkmedicationdoseeventtype.md)
- [`HKUserAnnotatedMedication`](hkuserannotatedmedication.md) — A reference to the tracked medication and the details a person can customize.
- [`HKUserAnnotatedMedicationQuery`](hkuserannotatedmedicationquery.md)
- [`HKUserAnnotatedMedicationType`](hkuserannotatedmedicationtype.md)
- [`HKHealthConceptDomain`](hkhealthconceptdomain.md) — A domain that represents a health concept.
- [`HKMedicationGeneralForm`](hkmedicationgeneralform.md) — The manufactured form of a medication.
- [`HKUserAnnotatedMedicationQueryDescriptor`](hkuserannotatedmedicationquerydescriptor.md)
