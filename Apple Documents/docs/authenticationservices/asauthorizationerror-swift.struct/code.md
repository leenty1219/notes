---
title: "ASAuthorizationError.Code"
path: /documentation/authenticationservices/asauthorizationerror-swift.struct/code
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationerror-swift.struct/code
kind: enum
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationError.Code

*Enumeration*

Codes that authorization errors can have.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum Code
```

## Topics

### Codes

- [`ASAuthorizationError.Code.canceled`](code/canceled.md) — The user canceled the authorization attempt.
- [`ASAuthorizationError.Code.failed`](code/failed.md) — The authorization attempt failed.
- [`ASAuthorizationError.Code.invalidResponse`](code/invalidresponse.md) — The authorization request received an invalid response.
- [`ASAuthorizationError.Code.notHandled`](code/nothandled.md) — The authorization request wasn’t handled.
- [`ASAuthorizationError.Code.unknown`](code/unknown.md) — The authorization attempt failed for an unknown reason.
- [`ASAuthorizationError.Code.notInteractive`](code/notinteractive.md) — The authorization request isn’t interactive.
- [`ASAuthorizationError.Code.credentialExport`](code/credentialexport.md) — The credential export request failed.
- [`ASAuthorizationError.Code.credentialImport`](code/credentialimport.md) — The credential import request failed.

### Enumeration Cases

- [`ASAuthorizationError.Code.deviceNotConfiguredForPasskeyCreation`](code/devicenotconfiguredforpasskeycreation.md) — This error signals that the device is not currently set up to create passkeys.
- [`ASAuthorizationError.Code.matchedExcludedCredential`](code/matchedexcludedcredential.md) — This error should only be returned when specifying @c excludedCredentials on a public key credential registration request.
- [`ASAuthorizationError.Code.preferSignInWithApple`](code/prefersigninwithapple.md) — This error signals the user has an existing Sign in with Apple account that they would prefer to use instead of continuing the current request.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Error Codes

- [`canceled`](canceled.md) — The user canceled the authorization attempt.
- [`failed`](failed.md) — The authorization attempt failed.
- [`invalidResponse`](invalidresponse.md) — The authorization request received an invalid response.
- [`notHandled`](nothandled.md) — The authorization request wasn’t handled.
- [`unknown`](unknown.md) — The authorization attempt failed for an unknown reason.
- [`credentialExport`](credentialexport.md) — The credential export request failed.
- [`credentialImport`](credentialimport.md) — The credential import request failed.
