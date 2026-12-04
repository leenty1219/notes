---
title: "type"
path: /documentation/contacts/cncontainer/type
url: https://developer.apple.com/documentation/contacts/cncontainer/type
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# type

*Instance Property*

The type of the container.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var type: CNContainerType { get }
```

## Discussion

To learn more about different container types, see [`CNContainerType`](../cncontainertype.md).

## See Also

### Getting the Container Information

- [`name`](name.md) — The name of the container.
- [`identifier`](identifier.md) — The unique identifier for a contacts container on the device.
- [`CNContainerType`](../cncontainertype.md) — The container may be local on the device or associated with a server account that has contacts.
