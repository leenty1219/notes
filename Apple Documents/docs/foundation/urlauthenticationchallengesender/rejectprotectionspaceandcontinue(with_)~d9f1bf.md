---
title: "rejectProtectionSpaceAndContinue(with:)"
path: /documentation/foundation/urlauthenticationchallengesender/rejectprotectionspaceandcontinue(with:)
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallengesender/rejectprotectionspaceandcontinue(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# rejectProtectionSpaceAndContinue(with:)

*Instance Method*

Rejects the currently supplied protection space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func rejectProtectionSpaceAndContinue(with challenge: URLAuthenticationChallenge)
```

## Parameters

- `challenge`: The challenge that should be rejected.

## See Also

### Protocol Methods

- [`cancel(_:)`](cancel(__)~b0fffa.md) — Cancels a given authentication challenge.
- [`continueWithoutCredential(for:)`](continuewithoutcredential(for_)~13c98d.md) — Attempt to continue downloading a request without providing a credential for a given challenge.
- [`use(_:for:)`](use(__for_)~5fc25a.md) — Attempt to use a given credential for a given authentication challenge.
- [`performDefaultHandling(for:)`](performdefaulthandling(for_)~4a9f12.md) — Causes the system-provided default behavior to be used.
