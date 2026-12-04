---
title: "URLSession.AuthChallengeDisposition"
path: /documentation/foundation/urlsession/authchallengedisposition
url: https://developer.apple.com/documentation/foundation/urlsession/authchallengedisposition
kind: enum
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSession.AuthChallengeDisposition

*Enumeration*

Constants passed by session or task delegates to the provided continuation block in response to an authentication challenge.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum AuthChallengeDisposition
```

## Topics

### Constants

- [`URLSession.AuthChallengeDisposition.useCredential`](authchallengedisposition/usecredential.md) — Use the specified credential, which may be `nil`.
- [`URLSession.AuthChallengeDisposition.performDefaultHandling`](authchallengedisposition/performdefaulthandling.md) — Use the default handling for the challenge as though this delegate method were not implemented. The provided credential parameter is ignored.
- [`URLSession.AuthChallengeDisposition.cancelAuthenticationChallenge`](authchallengedisposition/cancelauthenticationchallenge.md) — Cancel the entire request. The provided credential parameter is ignored.
- [`URLSession.AuthChallengeDisposition.rejectProtectionSpace`](authchallengedisposition/rejectprotectionspace.md) — Reject this challenge, and call the authentication delegate method again with the next authentication protection space. The provided credential parameter is ignored.

### Initializers

- [`init(rawValue:)`](authchallengedisposition/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling authentication challenges

- [`urlSession(_:didReceive:completionHandler:)`](../urlsessiondelegate/urlsession(__didreceive_completionhandler_)~12a0b4.md) — Requests credentials from the delegate in response to a session-level authentication request from the remote server.
