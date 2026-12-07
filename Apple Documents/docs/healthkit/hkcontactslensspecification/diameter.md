---
title: "diameter"
path: /documentation/healthkit/hkcontactslensspecification/diameter
url: https://developer.apple.com/documentation/healthkit/hkcontactslensspecification/diameter
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# diameter

*Instance Property*

Part of the contact’s fit, it measures the diameter of the lens, measured in mm.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var diameter: HKQuantity? { get }
```

## Discussion

The property’s range is 9 to 15 mm.

## See Also

### Accessing the specification’s data

- [`baseCurve`](basecurve.md) — Part of the contact’s fit, it measures the curve of the back side of the contact, measured in mm.
