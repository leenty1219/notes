---
title: "init(predicate:)"
path: /documentation/healthkit/hkactivitysummaryquerydescriptor/init(predicate:)
url: https://developer.apple.com/documentation/healthkit/hkactivitysummaryquerydescriptor/init(predicate:)
kind: init
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# init(predicate:)

*Initializer*

Instantiates an activity summary query descriptor.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
init(predicate: NSPredicate?)
```

## Parameters

- `predicate`: A predicate that limits the results that the query returns. For a list of convenience methods for building predicates, see [`HKQuery`](../hkquery.md).
