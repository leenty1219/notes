---
title: "notANumber"
path: /documentation/foundation/nsdecimalnumber/notanumber
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/notanumber
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# notANumber

*Type Property*

A decimal number that specifies no number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying class var notANumber: NSDecimalNumber { get }
```

## Return Value

An `NSDecimalNumber` object that specifies no number.

## Discussion

Any arithmetic method receiving [`notANumber`](notanumber.md) as an argument returns [`notANumber`](notanumber.md).

This value can be a useful way of handling non-numeric data in an input file. This method can also be a useful response to calculation errors. For more information on calculation errors, see the [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](../nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md) method description in the [`NSDecimalNumberBehaviors`](../nsdecimalnumberbehaviors.md) protocol specification.

## See Also

### Creating a Decimal Number

- [`one`](one.md) — A decimal number equivalent to the number 1.0.
- [`zero`](zero.md) — A decimal number equivalent to the number 0.0.
