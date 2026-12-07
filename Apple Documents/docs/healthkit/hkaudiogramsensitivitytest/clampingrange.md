---
title: "clampingRange"
path: /documentation/healthkit/hkaudiogramsensitivitytest/clampingrange
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitytest/clampingrange
kind: property
module: HealthKit
platforms: "iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, macOS 15.1+, visionOS 2.1+, watchOS 11.1+"
---

# clampingRange

*Instance Property*

**Availability:** iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, macOS 15.1+, visionOS 2.1+, watchOS 11.1+

```swift
@NSCopying var clampingRange: HKAudiogramSensitivityPointClampingRange? { get }
```

## Discussion

If present, indicates that the range within which the sensitivity point should be clamped.
