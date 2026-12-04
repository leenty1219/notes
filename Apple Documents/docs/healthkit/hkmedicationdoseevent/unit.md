---
title: "unit"
path: /documentation/healthkit/hkmedicationdoseevent/unit
url: https://developer.apple.com/documentation/healthkit/hkmedicationdoseevent/unit
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# unit

*Instance Property*

The unit that the system associates with the medication when the person logs the dose.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@NSCopying var unit: HKUnit { get }
```

## Discussion

This ensures that the dose quantity is recorded with the correct measurement unit.
