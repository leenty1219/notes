---
title: "sourceTypes"
path: /documentation/healthkit/hkverifiableclinicalrecordquerydescriptor/sourcetypes
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordquerydescriptor/sourcetypes
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS"
---

# sourceTypes

*Instance Property*

The source for the verifiable clinical records, for example from a SMART Health Card or an EU Digital COVID Certificate.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS

```swift
var sourceTypes: [HKVerifiableClinicalRecordSourceType]
```

## Discussion

For a list of valid sources, see [`HKVerifiableClinicalRecordSourceType`](../hkverifiableclinicalrecordsourcetype.md).

## See Also

### Accessing Query Properties

- [`recordTypes`](recordtypes.md) — The types of records returned by this query.
- [`predicate`](predicate.md) — A predicate that limits the results returned by the query.
