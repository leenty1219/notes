---
title: "usesCPUOnly"
path: /documentation/coreml/mlpredictionoptions/usescpuonly
url: https://developer.apple.com/documentation/coreml/mlpredictionoptions/usescpuonly
kind: property
module: Core ML
platforms: "iOS 11.0+ (deprecated 15.0), iPadOS 11.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.13+ (deprecated 12.0), tvOS 11.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 8.0)"
---

# usesCPUOnly

*Instance Property*

A Boolean value that indicates whether a prediction is computed using only the CPU.

**Availability:** iOS 11.0+ (deprecated 15.0), iPadOS 11.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.13+ (deprecated 12.0), tvOS 11.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 8.0)

```swift
var usesCPUOnly: Bool { get set }
```

## Discussion

Your model should be restricted to the CPU if it might run in the background or if your app has other GPU intensive tasks.
