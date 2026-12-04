---
title: "keysSortedByValue(options:usingComparator:)"
path: /documentation/foundation/nsdictionary/keyssortedbyvalue(options:usingcomparator:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/keyssortedbyvalue(options:usingcomparator:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# keysSortedByValue(options:usingComparator:)

*Instance Method*

Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block and a specified set of options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func keysSortedByValue(options opts: NSSortOptions = [], usingComparator cmptr: (Any, Any) -> ComparisonResult) -> [Any]
```

## Parameters

- `opts`: A bitmask of sort options.
- `cmptr`: A comparator block.

## Return Value

An array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using `cmptr` with the options given in `opts`.

## See Also

### Sorting Dictionaries

- [`keysSortedByValue(using:)`](keyssortedbyvalue(using_)~a630dd.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values.
- [`keysSortedByValue(comparator:)`](keyssortedbyvalue(comparator_)~a6a863.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block.
