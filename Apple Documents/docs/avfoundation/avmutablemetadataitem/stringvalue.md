---
title: "stringValue"
path: /documentation/avfoundation/avmutablemetadataitem/stringvalue
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/stringvalue
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# stringValue

*Instance Property*

The value of the metadata item as a string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var stringValue: String? { get }
```

## Discussion

This value is `nil` if the system can’t represent the value as a string.

## See Also

### Accessing values

- [`value`](value.md) — The value for the mutable metadata item.
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for a metadata item.
- [`dataType`](datatype.md) — The data type of the metadata item’s value.
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number.
- [`dateValue`](datevalue.md) — The value of the metadata item as a date.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
