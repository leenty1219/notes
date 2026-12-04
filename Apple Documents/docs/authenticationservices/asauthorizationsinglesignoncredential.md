---
title: "ASAuthorizationSingleSignOnCredential"
path: /documentation/authenticationservices/asauthorizationsinglesignoncredential
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignoncredential
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# ASAuthorizationSingleSignOnCredential

*Class*

A credential that results from a successful single sign-on (SSO) authentication.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class ASAuthorizationSingleSignOnCredential
```

## Topics

### Identifying a User

- [`identityToken`](asauthorizationsinglesignoncredential/identitytoken.md) — A JSON Web Token (JWT) that securely communicates information about the user to your app.
- [`accessToken`](asauthorizationsinglesignoncredential/accesstoken.md) — An access token used to get an identity token.
- [`state`](asauthorizationsinglesignoncredential/state.md) — An arbitrary string that your app provided to the request that generated this credential.
- [`authorizedScopes`](asauthorizationsinglesignoncredential/authorizedscopes.md) — The contact information the user authorized your app to access.

### Parsing the Response

- [`authenticatedResponse`](asauthorizationsinglesignoncredential/authenticatedresponse.md) — The complete response authentication, including technology-specific values.

### Initializers

- [`init(coder:)`](asauthorizationsinglesignoncredential/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing enterprise single sign-on

- [`ASAuthorizationSingleSignOnProvider`](asauthorizationsinglesignonprovider.md) — A mechanism for generating requests to authenticate users with third-party providers.
- [`ASAuthorizationProviderExtensionAuthorizationRequestHandler`](asauthorizationproviderextensionauthorizationrequesthandler.md) — An interface through which a single sign-on (SSO) authentication provider extension handles authentication requests.
- [`ASAuthorizationProviderExtensionAuthorizationResult`](asauthorizationproviderextensionauthorizationresult.md) — The result of an authorization request.
- [`ASAuthorizationController.RequestOptions`](asauthorizationcontroller/requestoptions.md) — Options that modify how a controller performs authorization requests.
