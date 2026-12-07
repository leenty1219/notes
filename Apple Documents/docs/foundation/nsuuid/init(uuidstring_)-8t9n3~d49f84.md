---
title: "init(uuidString:)"
path: /documentation/foundation/nsuuid/init(uuidstring:)-8t9n3
url: https://developer.apple.com/documentation/foundation/nsuuid/init(uuidstring:)-8t9n3
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(uuidString:)

*Initializer*

Initializes a new UUID with the formatted string.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(uuidString string: String)
```

## Parameters

- `string`: The source string containing the UUID. The standard format for UUIDs represented in ASCII is a string punctuated by hyphens, for example `68753A44-4D6F-1226-9C60-0050E4C00067`.

## Return Value

A new UUID object. Returns `nil` for invalid strings.

## See Also

### Creating UUIDs

- [`init()`](init().md) — Initializes a new UUID with RFC 4122 version 4 random bytes.
- [`init(uuidBytes:)`](init(uuidbytes_)-2p4d5~cd02ff.md) — Initializes a new UUID with the given bytes.
