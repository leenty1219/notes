---
title: "stopValidating()"
path: /documentation/avfoundation/avcaptionconversionvalidator/stopvalidating()
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionvalidator/stopvalidating()
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# stopValidating()

*Instance Method*

Stops the active validation operation.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func stopValidating()
```

## Discussion

You can call this method at any time, even within the validator’s callback to its handler.

Calling this method stops validation and changes the [`status`](status-swift.property.md) value to [`AVCaptionConversionValidator.Status.stopped`](status-swift.enum/stopped.md).

## See Also

### Validating captions

- [`validateCaptionConversion(warningHandler:)`](validatecaptionconversion(warninghandler_)~b11e27.md) — Validates the object’s captions.
- [`warnings`](warnings.md) — The collection of warnings the validator encountered.
- [`AVCaptionConversionWarning`](../avcaptionconversionwarning.md) — An object that represents a conversion warning produced by a validator.
