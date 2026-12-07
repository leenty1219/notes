---
title: "userInfoValueProvider(forDomain:)"
path: /documentation/foundation/nserror/userinfovalueprovider(fordomain:)
url: https://developer.apple.com/documentation/foundation/nserror/userinfovalueprovider(fordomain:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfoValueProvider(forDomain:)

*Type Method*

Returns any user info provider specified for a given error domain.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func userInfoValueProvider(forDomain errorDomain: String) -> (@Sendable (any Error, String) -> Any?)?
```

## Parameters

- `errorDomain`: The error domain of the user info provider.

## Return Value

The user info provider of the error domain, or `nil` if none is specified.

## See Also

### Providing Error User Info

- [`setUserInfoValueProvider(forDomain:provider:)`](setuserinfovalueprovider(fordomain_provider_)~c6ff51.md) — Specifies a block to call when the corresponding property is not present in the user info dictionary.
- [`ErrorUserInfoKey`](../erroruserinfokey.md) — These keys may exist in the user info dictionary.
- [`NSError.UserInfoKey`](userinfokey.md) — These keys may exist in the user info dictionary.
