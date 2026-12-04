---
title: "use(_:for:)"
path: /documentation/foundation/urlauthenticationchallengesender/use(_:for:)
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallengesender/use(_:for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# use(_:for:)

*Instance Method*

Attempt to use a given credential for a given authentication challenge.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func use(_ credential: URLCredential, for challenge: URLAuthenticationChallenge)
```

## Parameters

- `credential`: The credential to use for authentication.
- `challenge`: The challenge for which to use `credential`.

## Discussion

This method has no effect if it is called with an authentication challenge that has already been handled.

## See Also

### Protocol Methods

- [`cancel(_:)`](cancel(__)~b0fffa.md) — Cancels a given authentication challenge.
- [`continueWithoutCredential(for:)`](continuewithoutcredential(for_)~13c98d.md) — Attempt to continue downloading a request without providing a credential for a given challenge.
- [`performDefaultHandling(for:)`](performdefaulthandling(for_)~4a9f12.md) — Causes the system-provided default behavior to be used.
- [`rejectProtectionSpaceAndContinue(with:)`](rejectprotectionspaceandcontinue(with_)~d9f1bf.md) — Rejects the currently supplied protection space.
