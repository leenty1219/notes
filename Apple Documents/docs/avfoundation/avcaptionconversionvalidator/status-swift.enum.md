---
title: "AVCaptionConversionValidator.Status"
path: /documentation/avfoundation/avcaptionconversionvalidator/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionvalidator/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionConversionValidator.Status

*Enumeration*

Constants that indicate the status of a validator.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum Status
```

## Topics

### Validation statuses

- [`AVCaptionConversionValidator.Status.unknown`](status-swift.enum/unknown.md) — A status that indicates the system didn’t initialize the validation operation.
- [`AVCaptionConversionValidator.Status.validating`](status-swift.enum/validating.md) — A status that indicates the system validation is in progress.
- [`AVCaptionConversionValidator.Status.completed`](status-swift.enum/completed.md) — A status that indicates the system validation is complete.
- [`AVCaptionConversionValidator.Status.stopped`](status-swift.enum/stopped.md) — A status that indicates the system validation stopped prior to completion.

### Initializers

- [`init(rawValue:)`](status-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Checking the status

- [`status`](status-swift.property.md) — A value that indicates the status of validation.
