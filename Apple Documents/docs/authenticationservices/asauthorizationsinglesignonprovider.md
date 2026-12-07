---
title: "ASAuthorizationSingleSignOnProvider"
path: /documentation/authenticationservices/asauthorizationsinglesignonprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignonprovider
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# ASAuthorizationSingleSignOnProvider

*Class*

A mechanism for generating requests to authenticate users with third-party providers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class ASAuthorizationSingleSignOnProvider
```

## Topics

### Creating an Authorization Provider

- [`init(identityProvider:)`](asauthorizationsinglesignonprovider/init(identityprovider_)~9541ac.md) — Creates a single sign-on (SSO) authorization provider.

### Creating Authorization Requests

- [`canPerformAuthorization`](asauthorizationsinglesignonprovider/canperformauthorization.md) — A Boolean value that indicates if the provider is capable of performing authorization within a given configuration.
- [`createRequest()`](asauthorizationsinglesignonprovider/createrequest().md) — Creates a single sign-on (SSO) authorization request.
- [`ASAuthorizationSingleSignOnRequest`](asauthorizationsinglesignonrequest.md) — An OpenID authorization request that provides single sign-on (SSO) functionality.
- [`ASAuthorizationOpenIDRequest`](asauthorizationopenidrequest.md) — An OpenID authorization request.

### Identifying the Identity Provider

- [`url`](asauthorizationsinglesignonprovider/url.md) — The URL of the identity provider.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationProvider`](asauthorizationprovider.md) — An interface that authorization providers must implement.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing enterprise single sign-on

- [`ASAuthorizationSingleSignOnCredential`](asauthorizationsinglesignoncredential.md) — A credential that results from a successful single sign-on (SSO) authentication.
- [`ASAuthorizationProviderExtensionAuthorizationRequestHandler`](asauthorizationproviderextensionauthorizationrequesthandler.md) — An interface through which a single sign-on (SSO) authentication provider extension handles authentication requests.
- [`ASAuthorizationProviderExtensionAuthorizationResult`](asauthorizationproviderextensionauthorizationresult.md) — The result of an authorization request.
- [`ASAuthorizationController.RequestOptions`](asauthorizationcontroller/requestoptions.md) — Options that modify how a controller performs authorization requests.
