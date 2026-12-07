---
title: "result(for:)"
path: /documentation/healthkit/hkuserannotatedmedicationquerydescriptor/result(for:)
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedicationquerydescriptor/result(for:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# result(for:)

*Instance Method*

Returns the user annotated medications given the query descriptor configuration. Returns the empty array if no HKUserAnnotatedMedication objects match.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func result(for healthStore: HKHealthStore) async throws -> [HKUserAnnotatedMedication]
```
