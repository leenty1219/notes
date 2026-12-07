---
title: "setCredential(_:type:)"
path: /documentation/localauthentication/lacontext/setcredential(_:type:)
url: https://developer.apple.com/documentation/localauthentication/lacontext/setcredential(_:type:)
kind: method
module: Local Authentication
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+"
---

# setCredential(_:type:)

*Instance Method*

Sets an application-provided credential to be used when evaluating authentication.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+

```swift
func setCredential(_ credential: Data?, type: LACredentialType) -> Bool
```

## Parameters

- `credential`: The credential to be used when evaluating the authentication context.

  Setting this parameter to `nil` removes any existing credential of the specified type.
- `type`: The type of the specified credential. For possible values, see [`LACredentialType`](../lacredentialtype.md).

## Return Value

[`true`](../../swift/true.md) if the credential was set, otherwise [`false`](../../swift/false.md).

## See Also

### Managing credentials

- [`isCredentialSet(_:)`](iscredentialset(__)~820a91.md) — Returns a Boolean value indicating whether the specified credential type is set.
- [`LACredentialType`](../lacredentialtype.md) — The types of credentials to be used for authentication.
