---
title: "predicateForElectrocardiograms(symptomsStatus:)"
path: /documentation/healthkit/hkquery/predicateforelectrocardiograms(symptomsstatus:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforelectrocardiograms(symptomsstatus:)
kind: method
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# predicateForElectrocardiograms(symptomsStatus:)

*Type Method*

Returns a predicate that matches electrocardiogram samples with the specified symptom status.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
class func predicateForElectrocardiograms(symptomsStatus: HKElectrocardiogram.SymptomsStatus) -> NSPredicate
```

## Parameters

- `symptomsStatus`: The target symptom status.

## Return Value

A predicate that matches electrocardiogram samples with the specified symptom status.

## Discussion

Use this convenience method to create a predicate that matches electrocardiogram samples with the specified symptom status. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

```swift
let forSymptomStatus = HKQuery.predicateForElectrocardiograms(symptomsStatus: .present)

let status = HKElectrocardiogram.SymptomsStatus.present.rawValue


let explicitForSymptomStatus = NSPredicate(format: "%K == %d", HKPredicateKeyPathECGSymptomsStatus, status)
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathECGSymptomsStatus`](../hkpredicatekeypathecgsymptomsstatus.md) — The key path for the sample’s symptom status.

### Creating electrocardiogram predicates

- [`predicateForElectrocardiograms(classification:)`](predicateforelectrocardiograms(classification_)~654a19.md) — Returns a predicate that matches electrocardiogram samples with the specified classification.
- [`predicateForObjectsAssociated(electrocardiogram:)`](predicateforobjectsassociated(electrocardiogram_)~7ef060.md) — Returns a predicate that matches symptom samples associated with the specified electrocardiogram.
