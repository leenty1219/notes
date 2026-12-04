---
title: "numberValue"
path: /documentation/avfoundation/avmutablemetadataitem/numbervalue
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/numbervalue
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# numberValue

*Instance Property*

The value of the metadata item as a number.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var numberValue: NSNumber? { get }
```

## Discussion

This value is `nil` if the system can’t represent the value as a number.

## See Also

### Accessing values

- [`value`](value.md) — The value for the mutable metadata item.
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for a metadata item.
- [`dataType`](datatype.md) — The data type of the metadata item’s value.
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string.
- [`dateValue`](datevalue.md) — The value of the metadata item as a date.
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value.
