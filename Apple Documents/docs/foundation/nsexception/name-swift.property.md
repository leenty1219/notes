---
title: "name"
path: /documentation/foundation/nsexception/name-swift.property
url: https://developer.apple.com/documentation/foundation/nsexception/name-swift.property
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# name

*Instance Property*

A string used to uniquely identify the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var name: NSExceptionName { get }
```

## See Also

### Related Documentation

- [`init(name:reason:userInfo:)`](init(name_reason_userinfo_)~88c741.md) — Initializes and returns a newly allocated exception object.

### Querying an NSException Object

- [`reason`](reason-swift.property.md) — A string containing a “human-readable” reason for the receiver.
- [`userInfo`](userinfo-swift.property.md) — A dictionary containing application-specific data pertaining to the receiver.
