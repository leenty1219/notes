---
title: "NSMetadataQueryDelegate"
path: /documentation/foundation/nsmetadataquerydelegate
url: https://developer.apple.com/documentation/foundation/nsmetadataquerydelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMetadataQueryDelegate

*Protocol*

An interface that enables the delegate of a metadata query to provide substitute results or attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSMetadataQueryDelegate : NSObjectProtocol
```

## Topics

### Getting Query Results

- [`metadataQuery(_:replacementObjectForResultObject:)`](nsmetadataquerydelegate/metadataquery(__replacementobjectforresultobject_)~eae1b0.md) — Returns a different object for a given query result object.
- [`metadataQuery(_:replacementValueForAttribute:value:)`](nsmetadataquerydelegate/metadataquery(__replacementvalueforattribute_value_)~d56826.md) — Returns a different value for a given attribute and value.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### File Search

- [`NSMetadataQuery`](nsmetadataquery.md) — A query that you perform against Spotlight metadata.
- [`NSMetadataItem`](nsmetadataitem.md) — The metadata associated with a file.
