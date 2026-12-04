---
title: "init(repeating:count:)"
path: /documentation/foundation/data/init(repeating:count:)
url: https://developer.apple.com/documentation/foundation/data/init(repeating:count:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(repeating:count:)

*Initializer*

Initialize a `Data` with a repeating byte pattern

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(repeating repeatedValue: UInt8, count: Int)
```

## Parameters

- `repeatedValue`: A byte to initialize the pattern
- `count`: The number of bytes the data initially contains initialized to the repeatedValue
