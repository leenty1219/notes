---
title: "device"
path: /documentation/healthkit/hkobject/device
url: https://developer.apple.com/documentation/healthkit/hkobject/device
kind: property
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# device

*Instance Property*

The device that generated the data for this object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var device: HKDevice? { get }
```

## See Also

### Accessing Properties

- [`uuid`](uuid.md) — The universally unique identifier (UUID) for this HealthKit object.
- [`metadata`](metadata.md) — The metadata for this HealthKit object.
- [`sourceRevision`](sourcerevision.md) — The app or device that created this object.
- [`source`](source.md) — A HealthKit source, representing the app or device that created this object. *(deprecated)*
