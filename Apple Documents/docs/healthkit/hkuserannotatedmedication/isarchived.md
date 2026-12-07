---
title: "isArchived"
path: /documentation/healthkit/hkuserannotatedmedication/isarchived
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedication/isarchived
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# isArchived

*Instance Property*

A Boolean value that indicates whether a medication is archived.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var isArchived: Bool { get }
```

## Discussion

The value is `true` if a person moves a medication to the archived section in the Health App. The value is `false` if a medication isn’t in the archived section.
