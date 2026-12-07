---
title: "encode(_:forKey:)"
path: /documentation/foundation/nscoder/encode(_:forkey:)-8tefb
url: https://developer.apple.com/documentation/foundation/nscoder/encode(_:forkey:)-8tefb
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# encode(_:forKey:)

*Instance Method*

Encodes a given Core Media time mapping structure and associates it with a specified key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func encode(_ timeMapping: CMTimeMapping, forKey key: String)
```

## Parameters

- `timeMapping`: A `CMTimeMapping` structure.
- `key`: The key with which to associate `timeMapping` in the archive.

## See Also

### Related Documentation

- [`decodeTimeMapping(forKey:)`](decodetimemapping(forkey_)~c5d124.md) — Returns the Core Media time mapping structure associated with a given key.

### Encoding Core Media Time Structures

- [`encode(_:forKey:)`](encode(__forkey_)-6wbby~b71719.md) — Encodes a given Core Media time structure and associates it with a specified key.
- [`encode(_:forKey:)`](encode(__forkey_)-46lo8~38e3b5.md) — Encodes a given Core Media time range structure and associates it with a specified key.
