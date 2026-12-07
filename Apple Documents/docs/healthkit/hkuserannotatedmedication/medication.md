---
title: "medication"
path: /documentation/healthkit/hkuserannotatedmedication/medication
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedication/medication
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# medication

*Instance Property*

A reference to the specific medication a person is tracking.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@NSCopying var medication: HKMedicationConcept { get }
```

## Discussion

This concept’s identifier is directly associated with the logged dose events.
