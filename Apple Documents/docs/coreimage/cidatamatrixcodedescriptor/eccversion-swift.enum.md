---
title: "CIDataMatrixCodeDescriptor.ECCVersion"
path: /documentation/coreimage/cidatamatrixcodedescriptor/eccversion-swift.enum
url: https://developer.apple.com/documentation/coreimage/cidatamatrixcodedescriptor/eccversion-swift.enum
kind: enum
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIDataMatrixCodeDescriptor.ECCVersion

*Enumeration*

Constants indicating the Data Matrix code ECC version.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum ECCVersion
```

## Overview

ECC 000 - 140 symbols offer five levels of error correction using convolutional code error correction. Each successive level or error correction offers more protection for the message data but increases the size of the symbol required to carry a given message. See the ISO/IEC 16022:2006 spec for other modes.

ECC 200 symbols utilize Reed-Solomon error correction. The error correction capacity for any given Data Matrix symbol is fixed by the size (in rows and columns) of the symbol. See Table 7 of ISO/IEC 16022:2006(E) for more details.

## Topics

### Enumeration Cases

- [`CIDataMatrixCodeDescriptor.ECCVersion.v000`](eccversion-swift.enum/v000.md) — Indicates error correction using convolutional code error correction with no data protection.
- [`CIDataMatrixCodeDescriptor.ECCVersion.v050`](eccversion-swift.enum/v050.md) — Indicates 1/4 of the symbol is dedicated to convolutional code error correction.
- [`CIDataMatrixCodeDescriptor.ECCVersion.v080`](eccversion-swift.enum/v080.md) — Indicates 1/3 of the symbol is dedicated to convolutional code error correction.
- [`CIDataMatrixCodeDescriptor.ECCVersion.v100`](eccversion-swift.enum/v100.md) — Indicates 1/2 of the symbol is dedicated to convolutional code error correction.
- [`CIDataMatrixCodeDescriptor.ECCVersion.v140`](eccversion-swift.enum/v140.md) — Indicates 3/4 of the symbol is dedicated to convolutional code error correction.
- [`CIDataMatrixCodeDescriptor.ECCVersion.v200`](eccversion-swift.enum/v200.md) — Indicates error correction using Reed-Solomon error correction. Data protection overhead varies based on symbol size.

### Initializers

- [`init(rawValue:)`](eccversion-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
