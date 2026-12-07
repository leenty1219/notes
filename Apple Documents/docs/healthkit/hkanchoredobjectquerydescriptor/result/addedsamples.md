---
title: "addedSamples"
path: /documentation/healthkit/hkanchoredobjectquerydescriptor/result/addedsamples
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerydescriptor/result/addedsamples
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# addedSamples

*Instance Property*

An array containing the matching samples added to the HealthKit store.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
let addedSamples: [Sample]
```

## See Also

### Accessing the Results

- [`deletedObjects`](deletedobjects.md) — An array of objects deleted from the HealthKit store.
- [`newAnchor`](newanchor.md) — A value corresponding to the last sample that the anchor query has returned.
