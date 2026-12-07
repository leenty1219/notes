---
title: "identifier"
path: /documentation/contacts/cngroup/identifier
url: https://developer.apple.com/documentation/contacts/cngroup/identifier
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# identifier

*Instance Property*

The unique identifier for a group on the device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var identifier: String { get }
```

## Discussion

It is recommended that you use the identifier when re-fetching the group. The identifier can be persisted between app launches.

## See Also

### Getting the Group Information

- [`name`](name.md) — The name of the group.
