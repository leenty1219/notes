---
title: "ASWebAuthenticationSessionRequest"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest
kind: class
module: Authentication Services
platforms: "macOS 10.15+"
---

# ASWebAuthenticationSessionRequest

*Class*

A login session request that a web browser receives from an app.

**Availability:** macOS 10.15+

```swift
class ASWebAuthenticationSessionRequest
```

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](supporting-single-sign-on-in-a-web-browser-app.md)

## Topics

### Interpreting a request

- [`url`](aswebauthenticationsessionrequest/url.md) — The web address the browser should use to perform the authentication request.
- [`shouldUseEphemeralSession`](aswebauthenticationsessionrequest/shoulduseephemeralsession.md) — A Boolean that indicates whether the browser should use a private browsing session.
- [`uuid`](aswebauthenticationsessionrequest/uuid.md) — A unique identifier for the request.
- [`additionalHeaderFields`](aswebauthenticationsessionrequest/additionalheaderfields.md) — Additional headers to send when loading the initial URL.

### Finishing a request

- [`callback`](aswebauthenticationsessionrequest/callback.md) — The callback to listen for, which completes the request.
- [`ASWebAuthenticationSession.Callback`](aswebauthenticationsession/callback.md) — An object for evaluating navigation events in an authentication session.
- [`complete(withCallbackURL:)`](aswebauthenticationsessionrequest/complete(withcallbackurl_)~4efe70.md) — Indicates that the browser successfully completed the authentication attempt.
- [`cancelWithError(_:)`](aswebauthenticationsessionrequest/cancelwitherror(__)~ff78bb.md) — Indicates that the browser canceled the authentication attempt.

### Indicating completion

- [`delegate`](aswebauthenticationsessionrequest/delegate.md) — A delegate that the session request instance informs about authentication completion.
- [`ASWebAuthenticationSessionRequestDelegate`](aswebauthenticationsessionrequestdelegate.md) — An interface through which the session request can inform its delegate, which is typically a browser, about the outcome of the authentication attempt.

### Deprecated symbols

- [`callbackURLScheme`](aswebauthenticationsessionrequest/callbackurlscheme.md) — The scheme for the browser to use when returning the result of the authentication attempt to the app requesting it. *(deprecated)*

### Initializers

- [`init(coder:)`](aswebauthenticationsessionrequest/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Starting and Stopping a Session Request

- [`begin(_:)`](aswebauthenticationsessionwebbrowsersessionhandling/begin(__)~388974.md) — Handles the given session request from an app.
- [`cancel(_:)`](aswebauthenticationsessionwebbrowsersessionhandling/cancel(__)~b0fffa.md) — Cancels the process of handling the given request.
