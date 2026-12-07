---
title: "recordTypes"
path: /documentation/healthkit/hkverifiableclinicalrecordquery/recordtypes
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordquery/recordtypes
kind: property
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS"
---

# recordTypes

*Instance Property*

The type of records that this query returns.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS

```swift
var recordTypes: [String] { get }
```

## Discussion

For a list of the most common record types, see [`HKVerifiableClinicalRecordCredentialType`](../hkverifiableclinicalrecordcredentialtype.md).

## See Also

### Accessing the Metadata

- [`sourceTypes`](sourcetypes.md) — The format of the verifiable clinical record.
