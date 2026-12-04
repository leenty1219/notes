---
title: "URLAuthenticationChallenge"
path: /documentation/foundation/urlauthenticationchallenge
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallenge
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLAuthenticationChallenge

*Class*

A challenge from a server requiring authentication from the client.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLAuthenticationChallenge
```

## Overview

Your app receives authentication challenges in various [`URLSession`](urlsession.md), [`NSURLConnection`](nsurlconnection.md), and [`NSURLDownload`](nsurldownload.md) delegate methods, such as [`urlSession(_:task:didReceive:completionHandler:)`](urlsessiontaskdelegate/urlsession(__task_didreceive_completionhandler_)~864868.md). These objects provide the information you’ll need when deciding how to handle a server’s request for authentication.

At the core of that authentication challenge is a *protection space* that defines the type of authentication being requested, the host and port number, the networking protocol, and (where applicable) the authentication realm (a group of related URLs on the same server that share a single set of credentials).

## Topics

### Creating an authentication challenge instance

- [`init(authenticationChallenge:sender:)`](urlauthenticationchallenge/init(authenticationchallenge_sender_)~5c59d3.md) — Creates an authentication challenge from an existing challenge instance.
- [`init(protectionSpace:proposedCredential:previousFailureCount:failureResponse:error:sender:)`](urlauthenticationchallenge/init(protectionspace_proposedcredential_previousfailurecount_failureresponse_error_sender_)~39adde.md) — Initializes an authentication challenge from parameters you provide.

### Inspecting the authentication challenge

- [`protectionSpace`](urlauthenticationchallenge/protectionspace.md) — The receiver’s protection space.

### Getting properties of previous authentication attempts

- [`failureResponse`](urlauthenticationchallenge/failureresponse.md) — The URL response object representing the last authentication failure.
- [`previousFailureCount`](urlauthenticationchallenge/previousfailurecount.md) — The receiver’s count of failed authentication attempts.
- [`proposedCredential`](urlauthenticationchallenge/proposedcredential.md) — The proposed credential for this challenge.

### Getting authentication errors

- [`error`](urlauthenticationchallenge/error.md) — The error object representing the last authentication failure.

### Legacy

- [`sender`](urlauthenticationchallenge/sender.md) — The sender of the challenge.

### Initializers

- [`init(coder:)`](urlauthenticationchallenge/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authentication and credentials

- [Handling an authentication challenge](handling-an-authentication-challenge.md) — Respond appropriately when a server demands authentication for a URL request.
- [`URLCredential`](urlcredential.md) — `A`n authentication credential consisting of information specific to the type of credential and the type of persistent storage to use, if any.
- [`URLCredentialStorage`](urlcredentialstorage.md) — The manager of a shared credentials cache.
- [`URLProtectionSpace`](urlprotectionspace.md) — A server or an area on a server, commonly referred to as a realm, that requires authentication.
