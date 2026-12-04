---
title: "isEqual(to:)"
path: /documentation/foundation/nsdictionary/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether the contents of the receiving dictionary are equal to the contents of another given dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to otherDictionary: [AnyHashable : Any]) -> Bool
```

## Parameters

- `otherDictionary`: The dictionary with which to compare the receiving dictionary.

## Return Value

[`true`](../../swift/true.md) if the contents of `otherDictionary` are equal to the contents of the receiving dictionary, otherwise [`false`](../../swift/false.md).

## Discussion

Two dictionaries have equal contents if they each hold the same number of entries and, for a given key, the corresponding value objects in each dictionary satisfy the [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) test.

## See Also

### Related Documentation

- [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.
