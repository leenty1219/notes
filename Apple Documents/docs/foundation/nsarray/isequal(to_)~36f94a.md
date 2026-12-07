---
title: "isEqual(to:)"
path: /documentation/foundation/nsarray/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsarray/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Compares the receiving array to another array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to otherArray: [Any]) -> Bool
```

## Parameters

- `otherArray`: An array.

## Return Value

[`true`](../../swift/true.md) if the contents of `otherArray` are equal to the contents of the receiving array, otherwise [`false`](../../swift/false.md).

## Discussion

Two arrays have equal contents if they each hold the same number of objects and objects at a given index in each array satisfy the [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) test.

## See Also

### Comparing Arrays

- [`firstObjectCommon(with:)`](firstobjectcommon(with_)~70e6c4.md) — Returns the first object contained in the receiving array that’s equal to an object in another given array.
