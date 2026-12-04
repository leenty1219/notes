---
title: "ASImportableCredentialScope"
path: /documentation/authenticationservices/asimportablecredentialscope
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredentialscope
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredentialScope

*Structure*

The scope for where a credential should be usable.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ASImportableCredentialScope
```

## Topics

### Structures

- [`ASImportableCredentialScope.AndroidAppCertificationFingerprint`](asimportablecredentialscope/androidappcertificationfingerprint.md)
- [`ASImportableCredentialScope.AndroidAppID`](asimportablecredentialscope/androidappid.md) — An identifier for an Android app.

### Initializers

- [`init(urls:androidApps:)`](asimportablecredentialscope/init(urls_androidapps_)~1daafc.md)

### Instance Properties

- [`androidApps`](asimportablecredentialscope/androidapps.md) — Android apps that are associated with this credential.
- [`urls`](asimportablecredentialscope/urls.md) — URLs where that are associated with this credential.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
