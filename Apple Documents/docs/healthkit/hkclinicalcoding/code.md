---
title: "code"
path: /documentation/healthkit/hkclinicalcoding/code
url: https://developer.apple.com/documentation/healthkit/hkclinicalcoding/code
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# code

*Instance Property*

The clinical code that represents a medical concept inside the coding system.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var code: String { get }
```

## Discussion

The format depends on the coding system. For example, RxNorm codes are numeric.
