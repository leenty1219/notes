---
title: "resultCount"
path: /documentation/foundation/nsmetadataqueryresultgroup/resultcount
url: https://developer.apple.com/documentation/foundation/nsmetadataqueryresultgroup/resultcount
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resultCount

*Instance Property*

The number of results returned by the result group.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var resultCount: Int { get }
```

## Discussion

For performance reasons, you should use this property rather than checking the `count` property on [`results`](results.md).

## See Also

### Getting Query Results

- [`attribute`](attribute.md) — The result group’s attribute name.
- [`value`](value.md) — The result group’s value.
- [`results`](results.md) — An array containing the result group’s result objects.
- [`result(at:)`](result(at_)~2aa026.md) — Returns the query result at a specific index.
- [`subgroups`](subgroups.md) — An array containing the result group’s subgroups.
