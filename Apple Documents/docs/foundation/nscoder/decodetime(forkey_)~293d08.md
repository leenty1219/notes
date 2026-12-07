---
title: "decodeTime(forKey:)"
path: /documentation/foundation/nscoder/decodetime(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodetime(forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# decodeTime(forKey:)

*Instance Method*

Returns the Core Media time structure associated with a given key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func decodeTime(forKey key: String) -> CMTime
```

## Parameters

- `key`: The key for a `CMTime` structure encoded in the receiver.

## Return Value

The `CMTime` structure associated with `key` in the archive.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](encode(__forkey_)-6wbby~b71719.md) — Encodes a given Core Media time structure and associates it with a specified key.

### Decoding Core Media Time Structures

- [`decodeTimeRange(forKey:)`](decodetimerange(forkey_)~b09cd3.md) — Returns the Core Media time range structure associated with a given key.
- [`decodeTimeMapping(forKey:)`](decodetimemapping(forkey_)~c5d124.md) — Returns the Core Media time mapping structure associated with a given key.
