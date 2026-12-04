---
title: "predicateForElectrocardiograms(classification:)"
path: /documentation/healthkit/hkquery/predicateforelectrocardiograms(classification:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforelectrocardiograms(classification:)
kind: method
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# predicateForElectrocardiograms(classification:)

*Type Method*

Returns a predicate that matches electrocardiogram samples with the specified classification.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
class func predicateForElectrocardiograms(classification: HKElectrocardiogram.Classification) -> NSPredicate
```

## Parameters

- `classification`: The target classification.

## Return Value

A predicate that matches electrocardiogram samples with the specified classification.

## Discussion

Use this convenience method to create a predicate that matches electrocardiogram samples with the specified classification. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

```swift
let forClassification = HKQuery.predicateForElectrocardiograms(classification: .atrialFibrillation)

let classification = HKElectrocardiogram.Classification.atrialFibrillation.rawValue

let explicitForClassification = NSPredicate(format: "%K == %d", HKPredicateKeyPathECGClassification, classification)
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathECGClassification`](../hkpredicatekeypathecgclassification.md) — The key path for the sample’s classification.

### Creating electrocardiogram predicates

- [`predicateForElectrocardiograms(symptomsStatus:)`](predicateforelectrocardiograms(symptomsstatus_)~1a6918.md) — Returns a predicate that matches electrocardiogram samples with the specified symptom status.
- [`predicateForObjectsAssociated(electrocardiogram:)`](predicateforobjectsassociated(electrocardiogram_)~7ef060.md) — Returns a predicate that matches symptom samples associated with the specified electrocardiogram.
