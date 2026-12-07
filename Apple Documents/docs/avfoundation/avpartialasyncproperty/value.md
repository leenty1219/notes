---
title: "value"
path: /documentation/avfoundation/avpartialasyncproperty/value
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/value
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# value

*Type Property*

The value of the metadata item.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var value: AVAsyncProperty<Root, (any NSCopying & NSObjectProtocol)?> { get }
```

## Mentioned in

- [Retrieving media metadata](../retrieving-media-metadata.md)

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading values

- [`dataType`](../avmetadataitem/datatype.md) — The data type of the metadata item’s value.
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string.
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number.
- [`dateValue`](datevalue.md) — The value of the metadata item as a date.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for the item.
