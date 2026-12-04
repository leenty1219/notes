---
title: "decodeTimeMapping(forKey:)"
path: /documentation/foundation/nscoder/decodetimemapping(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodetimemapping(forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# decodeTimeMapping(forKey:)

*Instance Method*

Returns the Core Media time mapping structure associated with a given key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func decodeTimeMapping(forKey key: String) -> CMTimeMapping
```

## Parameters

- `key`: The key for a `CMTimeMapping` structure encoded in the receiver.

## Return Value

The `CMTimeMapping` structure associated with `key` in the archive.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](encode(__forkey_)-8tefb~9e21ea.md) — Encodes a given Core Media time mapping structure and associates it with a specified key.

### Decoding Core Media Time Structures

- [`decodeTime(forKey:)`](decodetime(forkey_)~293d08.md) — Returns the Core Media time structure associated with a given key.
- [`decodeTimeRange(forKey:)`](decodetimerange(forkey_)~b09cd3.md) — Returns the Core Media time range structure associated with a given key.
