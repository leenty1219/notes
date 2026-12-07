---
title: "CIQRCodeDescriptor.ErrorCorrectionLevel"
path: /documentation/coreimage/ciqrcodedescriptor/errorcorrectionlevel-swift.enum
url: https://developer.apple.com/documentation/coreimage/ciqrcodedescriptor/errorcorrectionlevel-swift.enum
kind: enum
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIQRCodeDescriptor.ErrorCorrectionLevel

*Enumeration*

Constants indicating the percentage of the symbol that is dedicated to error correction.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum ErrorCorrectionLevel
```

## Topics

### Enumeration Cases

- [`CIQRCodeDescriptor.ErrorCorrectionLevel.levelH`](errorcorrectionlevel-swift.enum/levelh.md) — Indicates that approximately 65% of the symbol data is dedicated to error correction.
- [`CIQRCodeDescriptor.ErrorCorrectionLevel.levelL`](errorcorrectionlevel-swift.enum/levell.md) — Indicates that approximately 20% of the symbol data is dedicated to error correction.
- [`CIQRCodeDescriptor.ErrorCorrectionLevel.levelM`](errorcorrectionlevel-swift.enum/levelm.md) — Indicates that approximately 37% of the symbol data is dedicated to error correction.
- [`CIQRCodeDescriptor.ErrorCorrectionLevel.levelQ`](errorcorrectionlevel-swift.enum/levelq.md) — Indicates that approximately 55% of the symbol data is dedicated to error correction.

### Initializers

- [`init(rawValue:)`](errorcorrectionlevel-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
