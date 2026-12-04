---
title: "continueWithoutCredential(for:)"
path: /documentation/foundation/urlauthenticationchallengesender/continuewithoutcredential(for:)
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallengesender/continuewithoutcredential(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# continueWithoutCredential(for:)

*Instance Method*

Attempt to continue downloading a request without providing a credential for a given challenge.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func continueWithoutCredential(for challenge: URLAuthenticationChallenge)
```

## Parameters

- `challenge`: A challenge without authentication credentials.

## Discussion

This method has no effect if it is called with an authentication challenge that has already been handled.

## See Also

### Protocol Methods

- [`cancel(_:)`](cancel(__)~b0fffa.md) — Cancels a given authentication challenge.
- [`use(_:for:)`](use(__for_)~5fc25a.md) — Attempt to use a given credential for a given authentication challenge.
- [`performDefaultHandling(for:)`](performdefaulthandling(for_)~4a9f12.md) — Causes the system-provided default behavior to be used.
- [`rejectProtectionSpaceAndContinue(with:)`](rejectprotectionspaceandcontinue(with_)~d9f1bf.md) — Rejects the currently supplied protection space.
