---
title: "predicateForObjectsAssociated(electrocardiogram:)"
path: /documentation/healthkit/hkquery/predicateforobjectsassociated(electrocardiogram:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjectsassociated(electrocardiogram:)
kind: method
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS, visionOS 1.0+, watchOS 7.0+"
---

# predicateForObjectsAssociated(electrocardiogram:)

*Type Method*

Returns a predicate that matches symptom samples associated with the specified electrocardiogram.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS, visionOS 1.0+, watchOS 7.0+

```swift
class func predicateForObjectsAssociated(electrocardiogram: HKElectrocardiogram) -> NSPredicate
```

## Parameters

- `electrocardiogram`: The target electrocardiogram.

## Return Value

A predicate that matches symptom samples associated with the specified electrocardiogram.

## Discussion

If the [`HKElectrocardiogram`](../hkelectrocardiogram.md) sample’s [`symptomsStatus`](../hkelectrocardiogram/symptomsstatus-swift.property.md) property is [`HKElectrocardiogram.SymptomsStatus.present`](../hkelectrocardiogram/symptomsstatus-swift.enum/present.md), you can query for symptom samples associated with the electrocardiogram. See [Symptom Type Identifiers](../symptom-type-identifiers.md) for a complete list of symptom types.

## See Also

### Creating electrocardiogram predicates

- [`predicateForElectrocardiograms(classification:)`](predicateforelectrocardiograms(classification_)~654a19.md) — Returns a predicate that matches electrocardiogram samples with the specified classification.
- [`predicateForElectrocardiograms(symptomsStatus:)`](predicateforelectrocardiograms(symptomsstatus_)~1a6918.md) — Returns a predicate that matches electrocardiogram samples with the specified symptom status.
