---
title: "isEqual(to:)"
path: /documentation/foundation/nsvalue/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsvalue/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether the value object and another value object are equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to value: NSValue) -> Bool
```

## Parameters

- `value`: The other value object with which to compare the value object.

## Return Value

[`true`](../../swift/true.md) if both value objects are equal; otherwise, [`false`](../../swift/false.md).

## Discussion

The [`NSValue`](../nsvalue.md) class compares the type and contents of each value object to determine equality.
