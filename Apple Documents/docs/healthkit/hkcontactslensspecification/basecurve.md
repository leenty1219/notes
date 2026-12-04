---
title: "baseCurve"
path: /documentation/healthkit/hkcontactslensspecification/basecurve
url: https://developer.apple.com/documentation/healthkit/hkcontactslensspecification/basecurve
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# baseCurve

*Instance Property*

Part of the contact’s fit, it measures the curve of the back side of the contact, measured in mm.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var baseCurve: HKQuantity? { get }
```

## Discussion

The property’s range is 7.8 to 9.2 mm.

## See Also

### Accessing the specification’s data

- [`diameter`](diameter.md) — Part of the contact’s fit, it measures the diameter of the lens, measured in mm.
