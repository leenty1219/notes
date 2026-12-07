---
title: "result(at:)"
path: /documentation/foundation/nsmetadataqueryresultgroup/result(at:)
url: https://developer.apple.com/documentation/foundation/nsmetadataqueryresultgroup/result(at:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# result(at:)

*Instance Method*

Returns the query result at a specific index.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func result(at idx: Int) -> Any
```

## Parameters

- `idx`: The index of the desired result.

## Return Value

The query result at a specific index.

## Discussion

For performance reasons, you should use this method when retrieving a specific result, rather than they array contained in [`results`](results.md).

## See Also

### Getting Query Results

- [`attribute`](attribute.md) — The result group’s attribute name.
- [`value`](value.md) — The result group’s value.
- [`results`](results.md) — An array containing the result group’s result objects.
- [`resultCount`](resultcount.md) — The number of results returned by the result group.
- [`subgroups`](subgroups.md) — An array containing the result group’s subgroups.
