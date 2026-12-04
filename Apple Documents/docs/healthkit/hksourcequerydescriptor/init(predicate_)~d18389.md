---
title: "init(predicate:)"
path: /documentation/healthkit/hksourcequerydescriptor/init(predicate:)
url: https://developer.apple.com/documentation/healthkit/hksourcequerydescriptor/init(predicate:)
kind: init
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# init(predicate:)

*Initializer*

Creates a source query descriptor.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
init(predicate: HKSamplePredicate<Sample>)
```

## Parameters

- `predicate`: A predicate that defines the set of data used to identify sources. For a list of convenience methods for building predicates, see [`HKQuery`](../hkquery.md).
