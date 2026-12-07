---
title: "CGPDFDataFormat"
path: /documentation/coregraphics/cgpdfdataformat
url: https://developer.apple.com/documentation/coregraphics/cgpdfdataformat
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFDataFormat

*Enumeration*

The encoding format of PDF data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGPDFDataFormat
```

## Topics

### Constants

- [`CGPDFDataFormat.raw`](cgpdfdataformat/raw.md) — The data stream is not encoded.
- [`CGPDFDataFormat.jpegEncoded`](cgpdfdataformat/jpegencoded.md) — The data stream is encoded in JPEG format.
- [`CGPDFDataFormat.JPEG2000`](cgpdfdataformat/jpeg2000.md) — The data stream is encoded in JPEG-2000 format.

### Initializers

- [`init(rawValue:)`](cgpdfdataformat/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
