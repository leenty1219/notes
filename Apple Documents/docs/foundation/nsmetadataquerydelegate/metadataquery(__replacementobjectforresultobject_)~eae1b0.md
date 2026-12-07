---
title: "metadataQuery(_:replacementObjectForResultObject:)"
path: /documentation/foundation/nsmetadataquerydelegate/metadataquery(_:replacementobjectforresultobject:)
url: https://developer.apple.com/documentation/foundation/nsmetadataquerydelegate/metadataquery(_:replacementobjectforresultobject:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# metadataQuery(_:replacementObjectForResultObject:)

*Instance Method*

Returns a different object for a given query result object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func metadataQuery(_ query: NSMetadataQuery, replacementObjectForResultObject result: NSMetadataItem) -> Any
```

## Parameters

- `query`: The query that produced the result object to replace.
- `result`: The query result object to replace.

## Return Value

Object that replaces the query result object.

## Discussion

By default query result objects are instances of the [`NSMetadataItem`](../nsmetadataitem.md) class. By implementing this method, you can return an object of a different class type for the specified result object.

## See Also

### Related Documentation

- [File Metadata Search Programming Guide](https://developer.apple.com/library/archive/documentation/Carbon/Conceptual/SpotlightQuery/Concepts/Introduction.html#//apple_ref/doc/uid/TP40001841)

### Getting Query Results

- [`metadataQuery(_:replacementValueForAttribute:value:)`](metadataquery(__replacementvalueforattribute_value_)~d56826.md) — Returns a different value for a given attribute and value.
