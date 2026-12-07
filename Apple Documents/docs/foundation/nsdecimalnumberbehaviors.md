---
title: "NSDecimalNumberBehaviors"
path: /documentation/foundation/nsdecimalnumberbehaviors
url: https://developer.apple.com/documentation/foundation/nsdecimalnumberbehaviors
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNumberBehaviors

*Protocol*

A protocol that declares three methods that control the discretionary aspects of working with decimal numbers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSDecimalNumberBehaviors
```

## Overview

The [`scale()`](nsdecimalnumberbehaviors/scale().md) and [`roundingMode()`](nsdecimalnumberbehaviors/roundingmode().md) methods determine the precision of `NSDecimalNumber`’s return values and the way in which those values should be rounded to fit that precision. The [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md) method determines the way in which an `NSDecimalNumber` object should handle different calculation errors.

For an example of a class that adopts the `NSDecimalBehaviors` protocol, see the specification for [`NSDecimalNumberHandler`](nsdecimalnumberhandler.md).

## Topics

### Rounding

- [`roundingMode()`](nsdecimalnumberbehaviors/roundingmode().md) — Returns the way that `NSDecimalNumber`’s `decimalNumberBy...` methods round their return values.
- [`scale()`](nsdecimalnumberbehaviors/scale().md) — Returns the number of digits allowed after the decimal separator.

### Handling errors

- [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md) — Specifies what an `NSDecimalNumber` object will do when it encounters an error.

### Constants

- [`NSDecimalNumber.RoundingMode`](nsdecimalnumber/roundingmode.md) — These constants specify rounding behaviors.
- [`NSDecimalNumber.CalculationError`](nsdecimalnumber/calculationerror.md) — Calculation error constants used to describe an error in [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md).

## Relationships

### Conforming Types

- [`NSDecimalNumberHandler`](nsdecimalnumberhandler.md) — A class that adopts the decimal number behaviors protocol.

## See Also

### Managing Behavior

- [`defaultBehavior`](nsdecimalnumber/defaultbehavior.md) — The way arithmetic methods round off and handle error conditions.
- [`NSDecimalNumberHandler`](nsdecimalnumberhandler.md) — A class that adopts the decimal number behaviors protocol.
