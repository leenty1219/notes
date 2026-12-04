---
title: "CMSCertificateChainMode"
path: /documentation/security/cmscertificatechainmode
url: https://developer.apple.com/documentation/security/cmscertificatechainmode
kind: enum
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# CMSCertificateChainMode

*Enumeration*

Constants that can be set to specify what certificates to include in a signed message.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum CMSCertificateChainMode
```

## Overview

Use these with the [`CMSEncoderSetCertificateChainMode(_:_:)`](cmsencodersetcertificatechainmode(____)~4de0f4.md) function.

## Topics

### Constants

- [`CMSCertificateChainMode.none`](cmscertificatechainmode/none.md) — Don’t include any certificates.
- [`CMSCertificateChainMode.signerOnly`](cmscertificatechainmode/signeronly.md) — Only include signer certificates.
- [`CMSCertificateChainMode.chain`](cmscertificatechainmode/chain.md) — Include the signer certificate chain up to but not including the root certificate.
- [`CMSCertificateChainMode.chainWithRoot`](cmscertificatechainmode/chainwithroot.md) — Include the entire signer certificate chain, including the root certificate.

### Enumeration Cases

- [`CMSCertificateChainMode.chainWithRootOrFail`](cmscertificatechainmode/chainwithrootorfail.md)

### Initializers

- [`init(rawValue:)`](cmscertificatechainmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
