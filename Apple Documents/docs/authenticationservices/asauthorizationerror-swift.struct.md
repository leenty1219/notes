---
title: "ASAuthorizationError"
path: /documentation/authenticationservices/asauthorizationerror-swift.struct
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationerror-swift.struct
kind: struct
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationError

*Structure*

Errors that can occur during authorization.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ASAuthorizationError
```

## Topics

### Getting the Properties

- [`notInteractive`](asauthorizationerror-swift.struct/notinteractive.md)

### Error Domain

- [`errorDomain`](asauthorizationerror-swift.struct/errordomain.md)
- [`ASAuthorizationErrorDomain`](asauthorizationerrordomain.md) — The domain of authorization errors.

### Error Codes

- [`canceled`](asauthorizationerror-swift.struct/canceled.md) — The user canceled the authorization attempt.
- [`failed`](asauthorizationerror-swift.struct/failed.md) — The authorization attempt failed.
- [`invalidResponse`](asauthorizationerror-swift.struct/invalidresponse.md) — The authorization request received an invalid response.
- [`notHandled`](asauthorizationerror-swift.struct/nothandled.md) — The authorization request wasn’t handled.
- [`unknown`](asauthorizationerror-swift.struct/unknown.md) — The authorization attempt failed for an unknown reason.
- [`credentialExport`](asauthorizationerror-swift.struct/credentialexport.md) — The credential export request failed.
- [`credentialImport`](asauthorizationerror-swift.struct/credentialimport.md) — The credential import request failed.
- [`ASAuthorizationError.Code`](asauthorizationerror-swift.struct/code.md) — Codes that authorization errors can have.

### Type Properties

- [`deviceNotConfiguredForPasskeyCreation`](asauthorizationerror-swift.struct/devicenotconfiguredforpasskeycreation.md)
- [`matchedExcludedCredential`](asauthorizationerror-swift.struct/matchedexcludedcredential.md)
- [`preferSignInWithApple`](asauthorizationerror-swift.struct/prefersigninwithapple.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling Authorization Errors

- [`authorizationController(controller:didCompleteWithError:)`](asauthorizationcontrollerdelegate/authorizationcontroller(controller_didcompletewitherror_)~dd6acb.md) — Tells the delegate when authorization fails, and provides an error explaining why.
- [`ASAuthorizationErrorDomain`](asauthorizationerrordomain.md) — The domain of authorization errors.
