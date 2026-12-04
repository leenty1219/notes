---
title: "code"
path: /documentation/foundation/nserror/code
url: https://developer.apple.com/documentation/foundation/nserror/code
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# code

*Instance Property*

The error code.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var code: Int { get }
```

## Discussion

Note that errors are domain-specific.

## See Also

### Related Documentation

- [`localizedDescription`](localizeddescription.md) — A string containing the localized description of the error.

### Getting Error Properties

- [`domain`](domain.md) — A string containing the error domain.
- [`userInfo`](userinfo.md) — The user info dictionary.
