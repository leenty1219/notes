---
title: "init(uuidBytes:)"
path: /documentation/foundation/nsuuid/init(uuidbytes:)-2p4d5
url: https://developer.apple.com/documentation/foundation/nsuuid/init(uuidbytes:)-2p4d5
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(uuidBytes:)

*Initializer*

Initializes a new UUID with the given bytes.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(uuidBytes bytes: UnsafePointer<UInt8>?)
```

## Parameters

- `bytes`: Raw UUID bytes to use to create the UUID.

## Return Value

A new UUID object.

## See Also

### Creating UUIDs

- [`init()`](init().md) — Initializes a new UUID with RFC 4122 version 4 random bytes.
- [`init(uuidString:)`](init(uuidstring_)-8t9n3~d49f84.md) — Initializes a new UUID with the formatted string.
