---
title: "dateValue"
path: /documentation/avfoundation/avpartialasyncproperty/datevalue
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/datevalue
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# dateValue

*Type Property*

The value of the metadata item as a date.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var dateValue: AVAsyncProperty<Root, Date?> { get }
```

## Mentioned in

- [Retrieving media metadata](../retrieving-media-metadata.md)

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

This value is `nil` if the system can’t represent the value as a date.

## See Also

### Loading values

- [`dataType`](../avmetadataitem/datatype.md) — The data type of the metadata item’s value.
- [`value`](value.md) — The value of the metadata item.
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string.
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for the item.
