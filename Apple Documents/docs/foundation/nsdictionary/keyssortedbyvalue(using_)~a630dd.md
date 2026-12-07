---
title: "keysSortedByValue(using:)"
path: /documentation/foundation/nsdictionary/keyssortedbyvalue(using:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/keyssortedbyvalue(using:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# keysSortedByValue(using:)

*Instance Method*

Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func keysSortedByValue(using comparator: Selector) -> [Any]
```

## Parameters

- `comparator`: A selector that specifies the method to use to compare the values in the dictionary.

  The `comparator` method should return `NSOrderedAscending` if the dictionary value is smaller than the argument, `NSOrderedDescending` if the dictionary value is larger than the argument, and `NSOrderedSame` if they are equal.

## Return Value

An array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values.

## Discussion

Pairs of dictionary values are compared using the comparison method specified by `comparator`; the `comparator` message is sent to one of the values and has as its single argument the other value from the dictionary.

## See Also

### Related Documentation

- [`allKeys`](allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`sortedArray(using:)`](../nsarray/sortedarray(using_)-9nhh9~68e22d.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.

### Sorting Dictionaries

- [`keysSortedByValue(comparator:)`](keyssortedbyvalue(comparator_)~a6a863.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block.
- [`keysSortedByValue(options:usingComparator:)`](keyssortedbyvalue(options_usingcomparator_)~8bfda1.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block and a specified set of options.
