---
title: "recordTypes"
path: /documentation/healthkit/hkverifiableclinicalrecordquerydescriptor/recordtypes
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordquerydescriptor/recordtypes
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS"
---

# recordTypes

*Instance Property*

The types of records returned by this query.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS

```swift
var recordTypes: [HKVerifiableClinicalRecordCredentialType]
```

## Discussion

For a list of valid record types, see [`HKVerifiableClinicalRecordCredentialType`](../hkverifiableclinicalrecordcredentialtype.md).

## See Also

### Accessing Query Properties

- [`sourceTypes`](sourcetypes.md) — The source for the verifiable clinical records, for example from a SMART Health Card or an EU Digital COVID Certificate.
- [`predicate`](predicate.md) — A predicate that limits the results returned by the query.
