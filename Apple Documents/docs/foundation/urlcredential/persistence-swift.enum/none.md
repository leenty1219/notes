---
title: "URLCredential.Persistence.none"
path: /documentation/foundation/urlcredential/persistence-swift.enum/none
url: https://developer.apple.com/documentation/foundation/urlcredential/persistence-swift.enum/none
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCredential.Persistence.none

*Case*

The credential should not be stored.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case none
```

## See Also

### Persistence strategies

- [`URLCredential.Persistence.forSession`](forsession.md) — The credential should be stored only for this session.
- [`URLCredential.Persistence.permanent`](permanent.md) — The credential should be stored in the keychain.
- [`URLCredential.Persistence.synchronizable`](synchronizable.md) — The credential should be stored permanently in the keychain, and in addition should be distributed to other devices based on the owning Apple ID.
