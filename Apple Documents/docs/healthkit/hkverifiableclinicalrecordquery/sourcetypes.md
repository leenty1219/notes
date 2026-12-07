---
title: "sourceTypes"
path: /documentation/healthkit/hkverifiableclinicalrecordquery/sourcetypes
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordquery/sourcetypes
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+"
---

# sourceTypes

*Instance Property*

The format of the verifiable clinical record.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+

```swift
var sourceTypes: [HKVerifiableClinicalRecordSourceType] { get }
```

## Discussion

For a list of valid formats, see [`HKVerifiableClinicalRecordSourceType`](../hkverifiableclinicalrecordsourcetype.md).

## See Also

### Accessing the Metadata

- [`recordTypes`](recordtypes.md) — The type of records that this query returns.
