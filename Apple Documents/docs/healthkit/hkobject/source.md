---
title: "source"
path: /documentation/healthkit/hkobject/source
url: https://developer.apple.com/documentation/healthkit/hkobject/source
kind: property
module: HealthKit
platforms: "iOS 8.0+ (deprecated 9.0), iPadOS 8.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# source

*Instance Property*

A HealthKit source, representing the app or device that created this object.

**Availability:** iOS 8.0+ (deprecated 9.0), iPadOS 8.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
var source: HKSource { get }
```

## Discussion

The `source` property is only available on objects you have retrieved from the HealthKit store. When you create a new object, the source is set to `nil`. The system automatically sets the source property when you save the object to the HealthKit store. The source is then available the next time the object is retrieved from the store.

## See Also

### Accessing Properties

- [`uuid`](uuid.md) — The universally unique identifier (UUID) for this HealthKit object.
- [`metadata`](metadata.md) — The metadata for this HealthKit object.
- [`device`](device.md) — The device that generated the data for this object.
- [`sourceRevision`](sourcerevision.md) — The app or device that created this object.
