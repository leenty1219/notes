---
title: "CFRangeMake(_:_:)"
path: /documentation/corefoundation/cfrangemake(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrangemake(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRangeMake(_:_:)

*Function*

Declares and initializes a `CFRange` structure.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRangeMake(_ loc: CFIndex, _ len: CFIndex) -> CFRange
```

## Parameters

- `loc`: The starting location of the range.
- `len`: The length of the range.

## Return Value

An initialized structure of type [`CFRange`](cfrange.md).

## Discussion

This is an in-line convenience function for creating initialized [`CFRange`](cfrange.md) structures.
