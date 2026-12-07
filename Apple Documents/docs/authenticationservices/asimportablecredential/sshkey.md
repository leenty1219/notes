---
title: "ASImportableCredential.SSHKey"
path: /documentation/authenticationservices/asimportablecredential/sshkey
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/sshkey
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.SSHKey

*Structure*

A representation of SSHKey as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct SSHKey
```

## Topics

### Initializers

- [`init(keyType:privateKey:keyComment:creationDate:expiryDate:keyGenerationSource:)`](sshkey/init(keytype_privatekey_keycomment_creationdate_expirydate_keygenerationsource_)~c00917.md)

### Instance Properties

- [`creationDate`](sshkey/creationdate.md)
- [`expiryDate`](sshkey/expirydate.md)
- [`keyComment`](sshkey/keycomment.md)
- [`keyGenerationSource`](sshkey/keygenerationsource.md)
- [`keyType`](sshkey/keytype.md)
- [`privateKey`](sshkey/privatekey.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
