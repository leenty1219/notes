---
title: "init(uuidString:)"
path: /documentation/foundation/uuid/init(uuidstring:)
url: https://developer.apple.com/documentation/foundation/uuid/init(uuidstring:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(uuidString:)

*Initializer*

Creates a UUID from a string representation.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(uuidString string: String)
```

## Parameters

- `string`: The string representation of a UUID, such as `E621E1F8-C36C-495A-93FC-0C247A3E6E5F`.

## Discussion

Returns `nil` if the string isn’t a valid UUID representation.

## See Also

### Creating UUIDs

- [`init()`](init().md) — Creates a UUID with RFC 4122 version 4 random bytes.
- [`init(uuid:)`](init(uuid_)~4d8bf2.md) — Creates a UUID from the uuid C-language structure.
