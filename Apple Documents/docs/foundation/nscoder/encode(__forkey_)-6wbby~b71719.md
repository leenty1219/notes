---
title: "encode(_:forKey:)"
path: /documentation/foundation/nscoder/encode(_:forkey:)-6wbby
url: https://developer.apple.com/documentation/foundation/nscoder/encode(_:forkey:)-6wbby
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# encode(_:forKey:)

*Instance Method*

Encodes a given Core Media time structure and associates it with a specified key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func encode(_ time: CMTime, forKey key: String)
```

## Parameters

- `time`: A `CMTime` structure.
- `key`: The key with which to associate `time` in the archive.

## See Also

### Related Documentation

- [`decodeTime(forKey:)`](decodetime(forkey_)~293d08.md) — Returns the Core Media time structure associated with a given key.

### Encoding Core Media Time Structures

- [`encode(_:forKey:)`](encode(__forkey_)-46lo8~38e3b5.md) — Encodes a given Core Media time range structure and associates it with a specified key.
- [`encode(_:forKey:)`](encode(__forkey_)-8tefb~9e21ea.md) — Encodes a given Core Media time mapping structure and associates it with a specified key.
