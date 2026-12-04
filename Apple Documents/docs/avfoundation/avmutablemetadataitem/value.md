---
title: "value"
path: /documentation/avfoundation/avmutablemetadataitem/value
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/value
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# value

*Instance Property*

The value for the mutable metadata item.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
@NSCopying var value: (any NSCopying & NSObjectProtocol)? { get set }
```

## See Also

### Accessing values

- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for a metadata item.
- [`dataType`](datatype.md) — The data type of the metadata item’s value.
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string.
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number.
- [`dateValue`](datevalue.md) — The value of the metadata item as a date.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
