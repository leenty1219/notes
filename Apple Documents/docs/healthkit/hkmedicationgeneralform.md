---
title: "HKMedicationGeneralForm"
path: /documentation/healthkit/hkmedicationgeneralform
url: https://developer.apple.com/documentation/healthkit/hkmedicationgeneralform
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKMedicationGeneralForm

*Structure*

The manufactured form of a medication.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKMedicationGeneralForm
```

## Topics

### Initializers

- [`init(rawValue:)`](hkmedicationgeneralform/init(rawvalue_)~856649.md)

### Type Properties

- [`capsule`](hkmedicationgeneralform/capsule.md) — The medication comes in capsule form, such as a hard-shell capsule or softgel.
- [`cream`](hkmedicationgeneralform/cream.md) — The medication is applied as a cream.
- [`device`](hkmedicationgeneralform/device.md) — The medication is administered through a device, such as an infusion pump for controlled fluid delivery.
- [`drops`](hkmedicationgeneralform/drops.md) — The medication is taken as drops, for example eye drops or ear drops.
- [`foam`](hkmedicationgeneralform/foam.md) — The medication is applied as a foam.
- [`gel`](hkmedicationgeneralform/gel.md) — The medication is applied as a gel.
- [`inhaler`](hkmedicationgeneralform/inhaler.md) — The medication is delivered through an inhaler.
- [`injection`](hkmedicationgeneralform/injection.md) — The medication is given as an injection.
- [`liquid`](hkmedicationgeneralform/liquid.md) — The medication is taken as a liquid, such as a syrup.
- [`lotion`](hkmedicationgeneralform/lotion.md) — The medication is applied as a lotion.
- [`ointment`](hkmedicationgeneralform/ointment.md) — The medication is applied as an ointment.
- [`patch`](hkmedicationgeneralform/patch.md) — The medication is applied as a patch worn on the skin.
- [`powder`](hkmedicationgeneralform/powder.md) — The medication is taken as a powder.
- [`spray`](hkmedicationgeneralform/spray.md) — The medication is delivered as a spray, for example a nasal spray or throat spray.
- [`suppository`](hkmedicationgeneralform/suppository.md) — The medication is delivered as a suppository.
- [`tablet`](hkmedicationgeneralform/tablet.md) — The medication comes in tablet form, such as a pill or caplet.
- [`topical`](hkmedicationgeneralform/topical.md) — The medication is applied topically in a form that wasn’t specified.
- [`unknown`](hkmedicationgeneralform/unknown.md) — The system doesn’t know the general form of the medication.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Medication queries

- [`HKClinicalCoding`](hkclinicalcoding.md) — A clinical coding that represents a medical concept using a standardized coding system.
- [`HKHealthConceptIdentifier`](hkhealthconceptidentifier.md) — A unique identifier for a specific health concept within a domain.
- [`HKMedicationConcept`](hkmedicationconcept.md) — An object that describes a specific medication concept.
- [`HKMedicationDoseEvent`](hkmedicationdoseevent.md)
- [`HKMedicationDoseEventType`](hkmedicationdoseeventtype.md)
- [`HKUserAnnotatedMedication`](hkuserannotatedmedication.md) — A reference to the tracked medication and the details a person can customize.
- [`HKUserAnnotatedMedicationQuery`](hkuserannotatedmedicationquery.md)
- [`HKUserAnnotatedMedicationType`](hkuserannotatedmedicationtype.md)
- [`HKHealthConceptDomain`](hkhealthconceptdomain.md) — A domain that represents a health concept.
- [`HKUserAnnotatedMedicationQueryDescriptor`](hkuserannotatedmedicationquerydescriptor.md)
