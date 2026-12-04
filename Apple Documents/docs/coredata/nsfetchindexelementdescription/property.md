---
title: "property"
path: /documentation/coredata/nsfetchindexelementdescription/property
url: https://developer.apple.com/documentation/coredata/nsfetchindexelementdescription/property
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# property

*Instance Property*

A property description.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var property: NSPropertyDescription? { get }
```

## Discussion

This property may also be an [`NSExpressionDescription`](../nsexpressiondescription.md) that expresses a function.

## See Also

### Inspecting an Index Element Description

- [`collationType`](collationtype.md) — The type of collation that the index element uses, either binary or R-tree.
- [`indexDescription`](indexdescription.md)
- [`isAscending`](isascending.md) — A Boolean value that controls whether an index that supports direction is an ascending or descending index.
- [`propertyName`](propertyname.md) — The specified name in the property description.
