---
title: "init(rect:)"
path: /documentation/coreimage/cifiltershape/init(rect:)
url: https://developer.apple.com/documentation/coreimage/cifiltershape/init(rect:)
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# init(rect:)

*Initializer*

Initializes a filter shape object with a rectangle.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
init(rect r: CGRect)
```

## Parameters

- `r`: A rectangle. Core Image uses the rectangle specified by integer parts of the values in the `CGRect` data structure.

## Return Value

An initialized CIFilterShape object, or `nil` if the method fails.
