---
title: "zoneGroup(for:)"
path: /documentation/healthkit/hkworkoutactivity/zonegroup(for:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivity/zonegroup(for:)
kind: method
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# zoneGroup(for:)

*Instance Method*

Returns a zone group for the specified quantity type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func zoneGroup(for quantityType: HKQuantityType) -> HKWorkoutZoneGroup?
```

## Parameters

- `quantityType`: The quantity type for which to retrieve zone information.

## Return Value

The zone group for the quantity type, or `nil` if no zone information exists for the given type.

## See Also

### Accessing zone data

- [`zoneGroupsByType`](zonegroupsbytype.md) — A property that contains a dictionary that maps quantity types to their zone groups for this activity.
