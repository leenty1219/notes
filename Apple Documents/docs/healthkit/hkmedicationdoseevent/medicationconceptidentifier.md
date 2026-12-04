---
title: "medicationConceptIdentifier"
path: /documentation/healthkit/hkmedicationdoseevent/medicationconceptidentifier
url: https://developer.apple.com/documentation/healthkit/hkmedicationdoseevent/medicationconceptidentifier
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# medicationConceptIdentifier

*Instance Property*

The identifier of the medication concept the system associates with this dose event.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@NSCopying var medicationConceptIdentifier: HKHealthConceptIdentifier { get }
```

## Discussion

The system uses this identifier to link the dose event back to its [`HKMedicationConcept`](../hkmedicationconcept.md) object.
