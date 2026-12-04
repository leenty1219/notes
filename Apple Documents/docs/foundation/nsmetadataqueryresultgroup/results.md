---
title: "results"
path: /documentation/foundation/nsmetadataqueryresultgroup/results
url: https://developer.apple.com/documentation/foundation/nsmetadataqueryresultgroup/results
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# results

*Instance Property*

An array containing the result group’s result objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var results: [Any] { get }
```

## Discussion

The results array is a proxy object that is primarily intended for use with Cocoa bindings. While it is possible to copy the proxy array to get a “snapshot” of the complete current query results, it is generally not recommended due to performance and memory issues. To access individual result array elements you should instead use the [`resultCount`](resultcount.md) property and the [`result(at:)`](result(at_)~2aa026.md) method.

## See Also

### Getting Query Results

- [`attribute`](attribute.md) — The result group’s attribute name.
- [`value`](value.md) — The result group’s value.
- [`resultCount`](resultcount.md) — The number of results returned by the result group.
- [`result(at:)`](result(at_)~2aa026.md) — Returns the query result at a specific index.
- [`subgroups`](subgroups.md) — An array containing the result group’s subgroups.
