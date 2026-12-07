---
title: "decodeTimeRange(forKey:)"
path: /documentation/foundation/nscoder/decodetimerange(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodetimerange(forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# decodeTimeRange(forKey:)

*Instance Method*

Returns the Core Media time range structure associated with a given key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func decodeTimeRange(forKey key: String) -> CMTimeRange
```

## Parameters

- `key`: The key for a `CMTimeRange` structure encoded in the receiver.

## Return Value

The `CMTimeRange` structure associated with `key` in the archive.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](encode(__forkey_)-46lo8~38e3b5.md) — Encodes a given Core Media time range structure and associates it with a specified key.

### Decoding Core Media Time Structures

- [`decodeTime(forKey:)`](decodetime(forkey_)~293d08.md) — Returns the Core Media time structure associated with a given key.
- [`decodeTimeMapping(forKey:)`](decodetimemapping(forkey_)~c5d124.md) — Returns the Core Media time mapping structure associated with a given key.
