---
title: "AVCaptionSettingsKey"
path: /documentation/avfoundation/avcaptionsettingskey
url: https://developer.apple.com/documentation/avfoundation/avcaptionsettingskey
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionSettingsKey

*Structure*

A structure that defines dictionary keys to configure the caption converter and validator.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
struct AVCaptionSettingsKey
```

## Topics

### Keys

- [`mediaType`](avcaptionsettingskey/mediatype.md) — A key that identifies the output media type of a caption conversion operation.
- [`mediaSubType`](avcaptionsettingskey/mediasubtype.md) — A key that identifies the output media subtype of a caption conversion operation.
- [`timeCodeFrameDuration`](avcaptionsettingskey/timecodeframeduration.md) — A key that identifies the frame duration that the system uses for the time code.
- [`useDropFrameTimeCode`](avcaptionsettingskey/usedropframetimecode.md) — A key that identifies whether the system uses drop frame time code.

### Initializers

- [`init(rawValue:)`](avcaptionsettingskey/init(rawvalue_)~856649.md) — Creates a settings key with a string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Conversion and validation

- [`AVCaptionFormatConformer`](avcaptionformatconformer.md) — An object that converts a canonical caption to a specific format.
- [`AVCaptionConversionValidator`](avcaptionconversionvalidator.md) — An object that validates captions for a conversion operation.
