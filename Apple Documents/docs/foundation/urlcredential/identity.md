---
title: "identity"
path: /documentation/foundation/urlcredential/identity
url: https://developer.apple.com/documentation/foundation/urlcredential/identity
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# identity

*Instance Property*

The identity of this credential if it is a client certificate credential.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var identity: SecIdentity? { get }
```

## Discussion

This value is `nil` if the credential is not a client certificate credential.

## See Also

### Getting credential properties

- [`user`](user.md) — The credential’s user name.
- [`certificates`](certificates.md) — The intermediate certificates of the credential, if it is a client certificate credential.
- [`hasPassword`](haspassword.md) — A Boolean value that indicates whether the credential has a password.
- [`password`](password.md) — The credential’s password.
- [`persistence`](persistence-swift.property.md) — The credential’s persistence setting.
- [`URLCredential.Persistence`](persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
