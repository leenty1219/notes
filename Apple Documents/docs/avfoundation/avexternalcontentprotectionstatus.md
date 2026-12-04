---
title: "AVExternalContentProtectionStatus"
path: /documentation/avfoundation/avexternalcontentprotectionstatus
url: https://developer.apple.com/documentation/avfoundation/avexternalcontentprotectionstatus
kind: enum
module: AVFoundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+"
---

# AVExternalContentProtectionStatus

*Enumeration*

Constants that specify whether sufficient protection exists to display the content.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+

```swift
enum AVExternalContentProtectionStatus
```

## Topics

### Status values

- [`AVExternalContentProtectionStatus.pending`](avexternalcontentprotectionstatus/pending.md) — A status that indicates content protections are pending.
- [`AVExternalContentProtectionStatus.sufficient`](avexternalcontentprotectionstatus/sufficient.md) — A status that indicates sufficient protections exists for display.
- [`AVExternalContentProtectionStatus.insufficient`](avexternalcontentprotectionstatus/insufficient.md) — A status that indicates insufficient protections exists for display.

### Initializers

- [`init(rawValue:)`](avexternalcontentprotectionstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### FairPlay streaming

- [`AVContentKeySession`](avcontentkeysession.md) — An object that creates and tracks decryption keys for media data.
- [`AVContentKeySessionDelegate`](avcontentkeysessiondelegate.md) — A protocol that handles content key requests.
- [`AVContentKey`](avcontentkey.md) — An object that represents the content key decryptor.
- [`AVContentKeySpecifier`](avcontentkeyspecifier.md) — An object that uniquely identifies a content key.
- [`AVContentKeyRequest`](avcontentkeyrequest.md) — An object that encapsulates information about a content decryption key request issued from a content key session object.
- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.
- [`AVContentKeyResponse`](avcontentkeyresponse.md) — An object that encapsulates information about a response to a content decryption key request.
- [`AVSampleBufferAttachContentKey(_:_:_:)`](avsamplebufferattachcontentkey(______)~bc9c4d.md) — Attaches a content key to a sample buffer for the purpose of content decryption. *(deprecated)*
