---
title: "user"
path: /documentation/foundation/urlcredential/user
url: https://developer.apple.com/documentation/foundation/urlcredential/user
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# user

*Instance Property*

The credential’s user name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var user: String? { get }
```

## See Also

### Getting credential properties

- [`certificates`](certificates.md) — The intermediate certificates of the credential, if it is a client certificate credential.
- [`hasPassword`](haspassword.md) — A Boolean value that indicates whether the credential has a password.
- [`password`](password.md) — The credential’s password.
- [`identity`](identity.md) — The identity of this credential if it is a client certificate credential.
- [`persistence`](persistence-swift.property.md) — The credential’s persistence setting.
- [`URLCredential.Persistence`](persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
