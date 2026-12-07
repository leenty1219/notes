---
title: "deletedObjects"
path: /documentation/healthkit/hkanchoredobjectquerydescriptor/result/deletedobjects
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerydescriptor/result/deletedobjects
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# deletedObjects

*Instance Property*

An array of objects deleted from the HealthKit store.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
let deletedObjects: [HKDeletedObject]
```

## See Also

### Accessing the Results

- [`addedSamples`](addedsamples.md) — An array containing the matching samples added to the HealthKit store.
- [`newAnchor`](newanchor.md) — A value corresponding to the last sample that the anchor query has returned.
