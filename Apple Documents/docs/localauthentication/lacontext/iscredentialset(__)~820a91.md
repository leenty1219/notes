---
title: "isCredentialSet(_:)"
path: /documentation/localauthentication/lacontext/iscredentialset(_:)
url: https://developer.apple.com/documentation/localauthentication/lacontext/iscredentialset(_:)
kind: method
module: Local Authentication
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+"
---

# isCredentialSet(_:)

*Instance Method*

Returns a Boolean value indicating whether the specified credential type is set.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+

```swift
func isCredentialSet(_ type: LACredentialType) -> Bool
```

## Parameters

- `type`: The type of the credential. For possible values, see [`LACredentialType`](../lacredentialtype.md)

## Return Value

[`true`](../../swift/true.md) if the credential is set, otherwise [`false`](../../swift/false.md).

## See Also

### Managing credentials

- [`setCredential(_:type:)`](setcredential(__type_)~aac08c.md) — Sets an application-provided credential to be used when evaluating authentication.
- [`LACredentialType`](../lacredentialtype.md) — The types of credentials to be used for authentication.
