---
title: "AVCaptionFormatConformer"
path: /documentation/avfoundation/avcaptionformatconformer
url: https://developer.apple.com/documentation/avfoundation/avcaptionformatconformer
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionFormatConformer

*Class*

An object that converts a canonical caption to a specific format.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionFormatConformer
```

## Topics

### Creating a format conformer

- [`init(conversionSettings:)`](avcaptionformatconformer/init(conversionsettings_)~7f5bf2.md) — Creates a new object with format conversion settings.

### Conforming captions

- [`conformsCaptionsToTimeRange`](avcaptionformatconformer/conformscaptionstotimerange.md) — A Boolean value that indicates whether to conform the time range of a canonical caption.
- [`conformedCaption(for:)`](avcaptionformatconformer/conformedcaption(for_)~ea2f6c.md) — Creates a caption that conforms to a specific format.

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
- [`AVCaptionConversionValidator`](avcaptionconversionvalidator.md) — An object that validates captions for a conversion operation.
