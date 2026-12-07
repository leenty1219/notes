---
title: "newAnchor"
path: /documentation/healthkit/hkanchoredobjectquerydescriptor/result/newanchor
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerydescriptor/result/newanchor
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# newAnchor

*Instance Property*

A value corresponding to the last sample that the anchor query has returned.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
let newAnchor: HKQueryAnchor
```

## Discussion

Subsequent anchor object queries can use this anchor to receive only the samples saved and objects deleted after this query completed.

## See Also

### Accessing the Results

- [`addedSamples`](addedsamples.md) — An array containing the matching samples added to the HealthKit store.
- [`deletedObjects`](deletedobjects.md) — An array of objects deleted from the HealthKit store.
