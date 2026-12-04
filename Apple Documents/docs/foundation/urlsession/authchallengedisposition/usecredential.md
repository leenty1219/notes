---
title: "URLSession.AuthChallengeDisposition.useCredential"
path: /documentation/foundation/urlsession/authchallengedisposition/usecredential
url: https://developer.apple.com/documentation/foundation/urlsession/authchallengedisposition/usecredential
kind: case
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSession.AuthChallengeDisposition.useCredential

*Case*

Use the specified credential, which may be `nil`.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case useCredential
```

## Mentioned in

- [Performing manual server trust authentication](../../performing-manual-server-trust-authentication.md)

## See Also

### Constants

- [`URLSession.AuthChallengeDisposition.performDefaultHandling`](performdefaulthandling.md) — Use the default handling for the challenge as though this delegate method were not implemented. The provided credential parameter is ignored.
- [`URLSession.AuthChallengeDisposition.cancelAuthenticationChallenge`](cancelauthenticationchallenge.md) — Cancel the entire request. The provided credential parameter is ignored.
- [`URLSession.AuthChallengeDisposition.rejectProtectionSpace`](rejectprotectionspace.md) — Reject this challenge, and call the authentication delegate method again with the next authentication protection space. The provided credential parameter is ignored.
