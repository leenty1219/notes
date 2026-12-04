---
title: "persistence"
path: /documentation/foundation/urlcredential/persistence-swift.property
url: https://developer.apple.com/documentation/foundation/urlcredential/persistence-swift.property
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# persistence

*Instance Property*

The credential’s persistence setting.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var persistence: URLCredential.Persistence { get }
```

## See Also

### Getting credential properties

- [`user`](user.md) — The credential’s user name.
- [`certificates`](certificates.md) — The intermediate certificates of the credential, if it is a client certificate credential.
- [`hasPassword`](haspassword.md) — A Boolean value that indicates whether the credential has a password.
- [`password`](password.md) — The credential’s password.
- [`identity`](identity.md) — The identity of this credential if it is a client certificate credential.
- [`URLCredential.Persistence`](persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
