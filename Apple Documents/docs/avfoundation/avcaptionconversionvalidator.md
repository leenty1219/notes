---
title: "AVCaptionConversionValidator"
path: /documentation/avfoundation/avcaptionconversionvalidator
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionvalidator
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionConversionValidator

*Class*

An object that validates captions for a conversion operation.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionConversionValidator
```

## Topics

### Creating a validator

- [`init(captions:timeRange:conversionSettings:)`](avcaptionconversionvalidator/init(captions_timerange_conversionsettings_)~6365b8.md) — Creates an object that validates captions for a conversion operation.

### Inspecting the validator

- [`captions`](avcaptionconversionvalidator/captions.md) — The array of captions that the system validates.
- [`timeRange`](avcaptionconversionvalidator/timerange.md) — The time range of the media timeline in which the captions must exist.

### Validating captions

- [`validateCaptionConversion(warningHandler:)`](avcaptionconversionvalidator/validatecaptionconversion(warninghandler_)~b11e27.md) — Validates the object’s captions.
- [`warnings`](avcaptionconversionvalidator/warnings.md) — The collection of warnings the validator encountered.
- [`AVCaptionConversionWarning`](avcaptionconversionwarning.md) — An object that represents a conversion warning produced by a validator.
- [`stopValidating()`](avcaptionconversionvalidator/stopvalidating().md) — Stops the active validation operation.

### Checking the status

- [`status`](avcaptionconversionvalidator/status-swift.property.md) — A value that indicates the status of validation.
- [`AVCaptionConversionValidator.Status`](avcaptionconversionvalidator/status-swift.enum.md) — Constants that indicate the status of a validator.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Conversion and validation

- [`AVCaptionSettingsKey`](avcaptionsettingskey.md) — A structure that defines dictionary keys to configure the caption converter and validator.
- [`AVCaptionFormatConformer`](avcaptionformatconformer.md) — An object that converts a canonical caption to a specific format.
