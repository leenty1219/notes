---
title: "result(for:)"
path: /documentation/healthkit/hksourcequerydescriptor/result(for:)
url: https://developer.apple.com/documentation/healthkit/hksourcequerydescriptor/result(for:)
kind: method
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# result(for:)

*Instance Method*

Runs a one-shot query that asynchronously returns a snapshot of all the sources that saved matching data.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
func result(for healthStore: HKHealthStore) async throws -> [HKSource]
```

## Parameters

- `healthStore`: The access point for HealthKit data.
