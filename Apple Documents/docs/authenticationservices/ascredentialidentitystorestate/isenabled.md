---
title: "isEnabled"
path: /documentation/authenticationservices/ascredentialidentitystorestate/isenabled
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystorestate/isenabled
kind: property
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# isEnabled

*Instance Property*

A Boolean value indicating whether the credential identity store is enabled.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
var isEnabled: Bool { get }
```

## Discussion

You can only modify a credential identity store that’s enabled.

## See Also

### Checking the state

- [`supportsIncrementalUpdates`](supportsincrementalupdates.md) — A Boolean value indicating whether the credential identity store supports incremental updates.
