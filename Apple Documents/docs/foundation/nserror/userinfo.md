---
title: "userInfo"
path: /documentation/foundation/nserror/userinfo
url: https://developer.apple.com/documentation/foundation/nserror/userinfo
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

The user info dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [String : Any] { get }
```

## Discussion

If the user info dictionary has not been set, this property is `nil`.

On macOS 10.8 or later, if the user info dictionary has not been set, this property returns an empty dictionary.

## See Also

### Related Documentation

- [`localizedDescription`](localizeddescription.md) — A string containing the localized description of the error.

### Getting Error Properties

- [`code`](code.md) — The error code.
- [`domain`](domain.md) — A string containing the error domain.
