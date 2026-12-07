---
title: "predicate"
path: /documentation/healthkit/hkverifiableclinicalrecordquerydescriptor/predicate
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordquerydescriptor/predicate
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS"
---

# predicate

*Instance Property*

A predicate that limits the results returned by the query.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS

```swift
var predicate: NSPredicate?
```

## Discussion

If this property is `nil`, the query returns all records of the specified type.

## See Also

### Accessing Query Properties

- [`recordTypes`](recordtypes.md) — The types of records returned by this query.
- [`sourceTypes`](sourcetypes.md) — The source for the verifiable clinical records, for example from a SMART Health Card or an EU Digital COVID Certificate.
