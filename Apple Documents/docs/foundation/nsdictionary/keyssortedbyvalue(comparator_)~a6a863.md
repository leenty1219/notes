---
title: "keysSortedByValue(comparator:)"
path: /documentation/foundation/nsdictionary/keyssortedbyvalue(comparator:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/keyssortedbyvalue(comparator:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# keysSortedByValue(comparator:)

*Instance Method*

Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func keysSortedByValue(comparator cmptr: (Any, Any) -> ComparisonResult) -> [Any]
```

## Parameters

- `cmptr`: A comparator block.

## Return Value

An array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using `cmptr`.

## See Also

### Sorting Dictionaries

- [`keysSortedByValue(using:)`](keyssortedbyvalue(using_)~a630dd.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values.
- [`keysSortedByValue(options:usingComparator:)`](keyssortedbyvalue(options_usingcomparator_)~8bfda1.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block and a specified set of options.
