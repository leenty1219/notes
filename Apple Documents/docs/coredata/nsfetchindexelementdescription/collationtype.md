---
title: "collationType"
path: /documentation/coredata/nsfetchindexelementdescription/collationtype
url: https://developer.apple.com/documentation/coredata/nsfetchindexelementdescription/collationtype
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# collationType

*Instance Property*

The type of collation that the index element uses, either binary or R-tree.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var collationType: NSFetchIndexElementType { get set }
```

## See Also

### Inspecting an Index Element Description

- [`indexDescription`](indexdescription.md)
- [`isAscending`](isascending.md) — A Boolean value that controls whether an index that supports direction is an ascending or descending index.
- [`property`](property.md) — A property description.
- [`propertyName`](propertyname.md) — The specified name in the property description.
