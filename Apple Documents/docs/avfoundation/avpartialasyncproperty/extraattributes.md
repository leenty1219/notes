---
title: "extraAttributes"
path: /documentation/avfoundation/avpartialasyncproperty/extraattributes
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/extraattributes
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# extraAttributes

*Type Property*

A dictionary of additional attributes for the item.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var extraAttributes: AVAsyncProperty<Root, [AVMetadataExtraAttributeKey : Any]?> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading values

- [`dataType`](../avmetadataitem/datatype.md) — The data type of the metadata item’s value.
- [`value`](value.md) — The value of the metadata item.
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string.
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number.
- [`dateValue`](datevalue.md) — The value of the metadata item as a date.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
