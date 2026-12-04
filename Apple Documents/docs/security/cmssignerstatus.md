---
title: "CMSSignerStatus"
path: /documentation/security/cmssignerstatus
url: https://developer.apple.com/documentation/security/cmssignerstatus
kind: enum
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# CMSSignerStatus

*Enumeration*

The constants that indicate the status of the signature and signer information in a signed message.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum CMSSignerStatus
```

## Overview

These are obtained using the [`CMSDecoderCopySignerStatus(_:_:_:_:_:_:_:)`](cmsdecodercopysignerstatus(______________)~db950e.md) function.

## Topics

### Constants

- [`CMSSignerStatus.unsigned`](cmssignerstatus/unsigned.md) — The message was not signed.
- [`CMSSignerStatus.valid`](cmssignerstatus/valid.md) — The message was signed and both the signature and the signer certificate have been verified.
- [`CMSSignerStatus.needsDetachedContent`](cmssignerstatus/needsdetachedcontent.md) — The message was signed but has detached content. You must call the [`CMSDecoderSetDetachedContent(_:_:)`](cmsdecodersetdetachedcontent(____)~8303aa.md) function before ascertaining the signature status.
- [`CMSSignerStatus.invalidSignature`](cmssignerstatus/invalidsignature.md) — The message was signed but the signature is invalid.
- [`CMSSignerStatus.invalidCert`](cmssignerstatus/invalidcert.md) — The message was signed but the signer’s certificate could not be verified.
- [`CMSSignerStatus.invalidIndex`](cmssignerstatus/invalidindex.md) — The specified value for the signer index (`signerIndex` parameter) is greater than the number of signers of the message minus one (`signerIndex > (numSigners – 1)`).

### Initializers

- [`init(rawValue:)`](cmssignerstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
