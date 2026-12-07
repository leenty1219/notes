---
title: "ASAuthorizationProviderExtensionAuthorizationResult"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationresult
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationresult
kind: class
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# ASAuthorizationProviderExtensionAuthorizationResult

*Class*

The result of an authorization request.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
class ASAuthorizationProviderExtensionAuthorizationResult
```

## Topics

### Initializers

- [`init(httpAuthorizationHeaders:)`](asauthorizationproviderextensionauthorizationresult/init(httpauthorizationheaders_)-ywja~a0bc08.md) — Initializes an authorization with tokens stored in HTTP headers.
- [`init(httpResponse:httpBody:)`](asauthorizationproviderextensionauthorizationresult/init(httpresponse_httpbody_)-2j92m~244aac.md) — Initializes an authorization with a HTTP response and body.
- [`init(HTTPAuthorizationHeaders:)`](asauthorizationproviderextensionauthorizationresult/init(httpauthorizationheaders_)-932pm~9696da.md)
- [`init(HTTPResponse:httpBody:)`](asauthorizationproviderextensionauthorizationresult/init(httpresponse_httpbody_)-48yla~7d230a.md)

### Instance Properties

- [`httpAuthorizationHeaders`](asauthorizationproviderextensionauthorizationresult/httpauthorizationheaders.md) — A dictionary of authorization HTTP headers.
- [`httpResponse`](asauthorizationproviderextensionauthorizationresult/httpresponse.md) — The HTTP response for authentications.
- [`httpBody`](asauthorizationproviderextensionauthorizationresult/httpbody.md) — The HTTP response body.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Performing enterprise single sign-on

- [`ASAuthorizationSingleSignOnProvider`](asauthorizationsinglesignonprovider.md) — A mechanism for generating requests to authenticate users with third-party providers.
- [`ASAuthorizationSingleSignOnCredential`](asauthorizationsinglesignoncredential.md) — A credential that results from a successful single sign-on (SSO) authentication.
- [`ASAuthorizationProviderExtensionAuthorizationRequestHandler`](asauthorizationproviderextensionauthorizationrequesthandler.md) — An interface through which a single sign-on (SSO) authentication provider extension handles authentication requests.
- [`ASAuthorizationController.RequestOptions`](asauthorizationcontroller/requestoptions.md) — Options that modify how a controller performs authorization requests.
