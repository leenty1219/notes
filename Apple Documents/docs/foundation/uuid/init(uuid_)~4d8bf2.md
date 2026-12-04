---
title: "init(uuid:)"
path: /documentation/foundation/uuid/init(uuid:)
url: https://developer.apple.com/documentation/foundation/uuid/init(uuid:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(uuid:)

*Initializer*

Creates a UUID from the uuid C-language structure.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(uuid: uuid_t)
```

## Parameters

- `uuid`: The C-language structure of a UUID.

## See Also

### Creating UUIDs

- [`init()`](init().md) — Creates a UUID with RFC 4122 version 4 random bytes.
- [`init(uuidString:)`](init(uuidstring_)~4435f2.md) — Creates a UUID from a string representation.
