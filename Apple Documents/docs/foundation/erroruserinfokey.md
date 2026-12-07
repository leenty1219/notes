---
title: "ErrorUserInfoKey"
path: /documentation/foundation/erroruserinfokey
url: https://developer.apple.com/documentation/foundation/erroruserinfokey
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ErrorUserInfoKey

*Structure*

These keys may exist in the user info dictionary.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ErrorUserInfoKey
```

## Topics

### Type Properties

- [`NSURLErrorKey`](erroruserinfokey/nsurlerrorkey.md) *(deprecated)*
- [`filePathErrorKey`](erroruserinfokey/filepatherrorkey.md) *(deprecated)*
- [`helpAnchorErrorKey`](erroruserinfokey/helpanchorerrorkey.md) *(deprecated)*
- [`localizedDescriptionKey`](erroruserinfokey/localizeddescriptionkey.md) *(deprecated)*
- [`localizedFailureReasonErrorKey`](erroruserinfokey/localizedfailurereasonerrorkey.md) *(deprecated)*
- [`localizedRecoveryOptionsErrorKey`](erroruserinfokey/localizedrecoveryoptionserrorkey.md) *(deprecated)*
- [`localizedRecoverySuggestionErrorKey`](erroruserinfokey/localizedrecoverysuggestionerrorkey.md) *(deprecated)*
- [`recoveryAttempterErrorKey`](erroruserinfokey/recoveryattemptererrorkey.md) *(deprecated)*
- [`stringEncodingErrorKey`](erroruserinfokey/stringencodingerrorkey.md) *(deprecated)*
- [`underlyingErrorKey`](erroruserinfokey/underlyingerrorkey.md) *(deprecated)*

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Providing Error User Info

- [`setUserInfoValueProvider(forDomain:provider:)`](nserror/setuserinfovalueprovider(fordomain_provider_)~c6ff51.md) — Specifies a block to call when the corresponding property is not present in the user info dictionary.
- [`userInfoValueProvider(forDomain:)`](nserror/userinfovalueprovider(fordomain_)~168f97.md) — Returns any user info provider specified for a given error domain.
- [`NSError.UserInfoKey`](nserror/userinfokey.md) — These keys may exist in the user info dictionary.
