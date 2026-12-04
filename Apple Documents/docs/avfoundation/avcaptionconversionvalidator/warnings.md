---
title: "warnings"
path: /documentation/avfoundation/avcaptionconversionvalidator/warnings
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionvalidator/warnings
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# warnings

*Instance Property*

The collection of warnings the validator encountered.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var warnings: [AVCaptionConversionWarning] { get }
```

## Discussion

This property value may change while the validator’s status is [`AVCaptionConversionValidator.Status.validating`](status-swift.enum/validating.md).

## See Also

### Validating captions

- [`validateCaptionConversion(warningHandler:)`](validatecaptionconversion(warninghandler_)~b11e27.md) — Validates the object’s captions.
- [`AVCaptionConversionWarning`](../avcaptionconversionwarning.md) — An object that represents a conversion warning produced by a validator.
- [`stopValidating()`](stopvalidating().md) — Stops the active validation operation.
