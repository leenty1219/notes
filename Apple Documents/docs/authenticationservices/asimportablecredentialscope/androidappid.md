---
title: "ASImportableCredentialScope.AndroidAppID"
path: /documentation/authenticationservices/asimportablecredentialscope/androidappid
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredentialscope/androidappid
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredentialScope.AndroidAppID

*Structure*

An identifier for an Android app.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct AndroidAppID
```

## Topics

### Initializers

- [`init(bundleID:certificate:name:)`](androidappid/init(bundleid_certificate_name_)~59d717.md)

### Instance Properties

- [`bundleID`](androidappid/bundleid.md)
- [`certificate`](androidappid/certificate.md)
- [`name`](androidappid/name.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
