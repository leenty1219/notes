---
title: "URLCredential.Persistence.forSession"
path: /documentation/foundation/urlcredential/persistence-swift.enum/forsession
url: https://developer.apple.com/documentation/foundation/urlcredential/persistence-swift.enum/forsession
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCredential.Persistence.forSession

*Case*

The credential should be stored only for this session.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case forSession
```

## See Also

### Persistence strategies

- [`URLCredential.Persistence.none`](none.md) — The credential should not be stored.
- [`URLCredential.Persistence.permanent`](permanent.md) — The credential should be stored in the keychain.
- [`URLCredential.Persistence.synchronizable`](synchronizable.md) — The credential should be stored permanently in the keychain, and in addition should be distributed to other devices based on the owning Apple ID.
