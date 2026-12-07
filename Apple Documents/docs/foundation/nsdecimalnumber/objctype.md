---
title: "objCType"
path: /documentation/foundation/nsdecimalnumber/objctype
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/objctype
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objCType

*Instance Property*

A C string containing the Objective-C type for the data contained in the decimal number object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var objCType: UnsafePointer<CChar> { get }
```

## Discussion

For a decimal number object, this property always contains “d” (for double).

## See Also

### Accessing the Value

- [`decimalValue`](decimalvalue.md) — The decimal number’s value, expressed as an [`Decimal`](../decimal.md) structure.
- [`doubleValue`](doublevalue.md) — The decimal number’s closest approximate `double` value.
- [`description(withLocale:)`](description(withlocale_)~61f96a.md) — Returns a string representation of the decimal number appropriate for the specified locale.
