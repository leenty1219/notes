---
title: "doubleValue"
path: /documentation/foundation/nsdecimalnumber/doublevalue
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/doublevalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# doubleValue

*Instance Property*

The decimal number’s closest approximate `double` value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var doubleValue: Double { get }
```

## Discussion

Not all decimal numbers can be accurately represented using a `double` value.

## See Also

### Accessing the Value

- [`decimalValue`](decimalvalue.md) — The decimal number’s value, expressed as an [`Decimal`](../decimal.md) structure.
- [`description(withLocale:)`](description(withlocale_)~61f96a.md) — Returns a string representation of the decimal number appropriate for the specified locale.
- [`objCType`](objctype.md) — A C string containing the Objective-C type for the data contained in the decimal number object.
