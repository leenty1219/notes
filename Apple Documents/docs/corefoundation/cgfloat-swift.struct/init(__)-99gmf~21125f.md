---
title: "init(_:)"
path: /documentation/corefoundation/cgfloat-swift.struct/init(_:)-99gmf
url: https://developer.apple.com/documentation/corefoundation/cgfloat-swift.struct/init(_:)-99gmf
kind: init
module: Core Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 2.0+, Swift (deprecated 4.0)"
---

# init(_:)

*Initializer*

Creates a new value, rounded to the closest possible representation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 2.0+, Swift (deprecated 4.0)

```swift
init(_ number: NSNumber)
```

## Parameters

- `number`: The number to convert to a floating-point value.

## Discussion

If two representable values are equally close, the result is the value with more trailing zeros in its significand bit pattern.
