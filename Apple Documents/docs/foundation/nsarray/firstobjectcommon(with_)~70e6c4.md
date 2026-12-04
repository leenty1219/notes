---
title: "firstObjectCommon(with:)"
path: /documentation/foundation/nsarray/firstobjectcommon(with:)
url: https://developer.apple.com/documentation/foundation/nsarray/firstobjectcommon(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# firstObjectCommon(with:)

*Instance Method*

Returns the first object contained in the receiving array that’s equal to an object in another given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func firstObjectCommon(with otherArray: [Any]) -> Any?
```

## Parameters

- `otherArray`: An array.

## Return Value

Returns the first object contained in the receiving array that’s equal to an object in `otherArray`. If no such object is found, returns `nil`.

## Discussion

This method uses [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) to check for object equality.

## See Also

### Related Documentation

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.

### Comparing Arrays

- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Compares the receiving array to another array.
