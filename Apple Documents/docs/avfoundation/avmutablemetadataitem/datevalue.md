---
title: "dateValue"
path: /documentation/avfoundation/avmutablemetadataitem/datevalue
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/datevalue
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dateValue

*Instance Property*

The value of the metadata item as a date.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var dateValue: Date? { get }
```

## Discussion

This value is `nil` if the system can’t represent the value as a date.

## See Also

### Accessing values

- [`value`](value.md) — The value for the mutable metadata item.
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for a metadata item.
- [`dataType`](datatype.md) — The data type of the metadata item’s value.
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string.
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
