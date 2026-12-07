---
title: "UUID"
path: /documentation/foundation/nsuuid/uuid
url: https://developer.apple.com/documentation/foundation/nsuuid/uuid
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# UUID

*Type Method*

Create and returns a new UUID with RFC 4122 version 4 random bytes.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) UUID;
```

## Return Value

A new UUID object.

## See Also

### Creating UUIDs

- [`init()`](init().md) — Initializes a new UUID with RFC 4122 version 4 random bytes.
- [`init(uuidString:)`](init(uuidstring_)-8t9n3~d49f84.md) — Initializes a new UUID with the formatted string.
- [`init(uuidBytes:)`](init(uuidbytes_)-2p4d5~cd02ff.md) — Initializes a new UUID with the given bytes.
