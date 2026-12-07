---
title: "cancel(_:)"
path: /documentation/foundation/urlauthenticationchallengesender/cancel(_:)
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallengesender/cancel(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancel(_:)

*Instance Method*

Cancels a given authentication challenge.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancel(_ challenge: URLAuthenticationChallenge)
```

## Parameters

- `challenge`: The authentication challenge to cancel.

## See Also

### Related Documentation

- [URL Loading System](../url-loading-system.md) — Interact with URLs and communicate with servers using standard Internet protocols.

### Protocol Methods

- [`continueWithoutCredential(for:)`](continuewithoutcredential(for_)~13c98d.md) — Attempt to continue downloading a request without providing a credential for a given challenge.
- [`use(_:for:)`](use(__for_)~5fc25a.md) — Attempt to use a given credential for a given authentication challenge.
- [`performDefaultHandling(for:)`](performdefaulthandling(for_)~4a9f12.md) — Causes the system-provided default behavior to be used.
- [`rejectProtectionSpaceAndContinue(with:)`](rejectprotectionspaceandcontinue(with_)~d9f1bf.md) — Rejects the currently supplied protection space.
