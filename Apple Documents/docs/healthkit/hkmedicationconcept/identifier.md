---
title: "identifier"
path: /documentation/healthkit/hkmedicationconcept/identifier
url: https://developer.apple.com/documentation/healthkit/hkmedicationconcept/identifier
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# identifier

*Instance Property*

The unique identifier for the specific medication concept.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@NSCopying var identifier: HKHealthConceptIdentifier { get }
```

## Discussion

Each concept has one stable identifier that stays the same across devices. You can use this identifier to directly compare medications, for example, to check whether two objects represent the same medication.
