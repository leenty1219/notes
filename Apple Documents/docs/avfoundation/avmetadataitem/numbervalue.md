---
title: "numberValue"
path: /documentation/avfoundation/avmetadataitem/numbervalue
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/numbervalue
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# numberValue

*Instance Property*

The value of the metadata item as a number.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
var numberValue: NSNumber? { get }
```

## Discussion

This value is `nil` if the system can’t represent the value as a number.

## See Also

### Accessing values

- [`value`](value.md) — The value of the metadata item. *(deprecated)*
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for a metadata item. *(deprecated)*
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string. *(deprecated)*
- [`dateValue`](datevalue.md) — The value of the metadata item as a date. *(deprecated)*
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value. *(deprecated)*
