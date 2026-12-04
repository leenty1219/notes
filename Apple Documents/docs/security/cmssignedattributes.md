---
title: "CMSSignedAttributes"
path: /documentation/security/cmssignedattributes
url: https://developer.apple.com/documentation/security/cmssignedattributes
kind: struct
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# CMSSignedAttributes

*Structure*

Optional attributes you can add to a signed message.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct CMSSignedAttributes
```

## Overview

Use these flags with the [`CMSEncoderAddSignedAttributes(_:_:)`](cmsencoderaddsignedattributes(____)~7dde89.md) method to cause the encoder to add attributes to a signed message that can be interpreted by the recipient. These attributes are not used for unsigned messages.

## Topics

### Attributes

- [`attrSmimeCapabilities`](cmssignedattributes/attrsmimecapabilities.md) — Identify signature, encryption, and digest algorithms supported by the encoder.
- [`attrSmimeEncryptionKeyPrefs`](cmssignedattributes/attrsmimeencryptionkeyprefs.md) — Indicate that the signing certificate included with the message is the preferred one for S/MIME encryption.
- [`attrSmimeMSEncryptionKeyPrefs`](cmssignedattributes/attrsmimemsencryptionkeyprefs.md) — Indicate that the signing certificate included with the message is the preferred one for S/MIME encryption, but using an attribute object identifier (OID) preferred by Microsoft.
- [`attrSigningTime`](cmssignedattributes/attrsigningtime.md) — Include the signing time.
- [`attrAppleCodesigningHashAgility`](cmssignedattributes/attrapplecodesigninghashagility.md) — Include Apple codesigning hash agility.
- [`attrAppleCodesigningHashAgilityV2`](cmssignedattributes/attrapplecodesigninghashagilityv2.md) — Include Apple codesigning hash agility, version 2.
- [`attrAppleExpirationTime`](cmssignedattributes/attrappleexpirationtime.md) — Include the expiration time.

### Initializers

- [`init(rawValue:)`](cmssignedattributes/init(rawvalue_)~856649.md) — Initializes a new attributes structure.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
