---
title: "init(capacity:)"
path: /documentation/foundation/nsmutablearray/init(capacity:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/init(capacity:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(capacity:)

*Initializer*

Returns an array, initialized with enough memory to initially hold a given number of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(capacity numItems: Int)
```

## Parameters

- `numItems`: The initial capacity of the new array.

## Return Value

An array initialized with enough memory to hold `numItems` objects. The returned object might be different than the original receiver.

## Discussion

Mutable arrays expand as needed; `numItems` simply establishes the object’s initial capacity.

This method is a designated initializer.

## See Also

### Creating and Initializing a Mutable Array

- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md) — Creates and returns a mutable array containing the contents specified by a given URL.
- [`init()`](init().md) — Initializes a newly allocated array.
