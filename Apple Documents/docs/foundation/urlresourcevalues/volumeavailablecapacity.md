---
title: "volumeAvailableCapacity"
path: /documentation/foundation/urlresourcevalues/volumeavailablecapacity
url: https://developer.apple.com/documentation/foundation/urlresourcevalues/volumeavailablecapacity
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# volumeAvailableCapacity

*Instance Property*

The volume’s available capacity, in bytes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var volumeAvailableCapacity: Int? { get }
```

## See Also

### Volume capacity values

- [`volumeAvailableCapacityForImportantUsage`](volumeavailablecapacityforimportantusage.md) — The volume’s available capacity for storing important resources, in bytes.
- [`volumeAvailableCapacityForOpportunisticUsage`](volumeavailablecapacityforopportunisticusage.md) — The volume’s available capacity for storing nonessential resources, in bytes.
- [`volumeTotalCapacity`](volumetotalcapacity.md) — The volume’s total capacity, in bytes.
