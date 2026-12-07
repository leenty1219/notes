---
title: "decodeBool(forKey:)"
path: /documentation/foundation/nskeyedunarchiver/decodebool(forkey:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/decodebool(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeBool(forKey:)

*Instance Method*

Decodes a Boolean value associated with a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeBool(forKey key: String) -> Bool
```

## Parameters

- `key`: A key in the archive within the current decoding scope. `key` must not be `nil`.

## Return Value

The Boolean value associated with the key `key`. Returns [`false`](../../swift/false.md) if `key` does not exist.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](../nskeyedarchiver/encode(__forkey_)-9pxhm~805d00.md) — Encodes a given Boolean value and associates it with a key.

### Decoding Data

- [`containsValue(forKey:)`](containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether the archive contains a value for a given key within the current decoding scope.
- [`decodeDecodable(_:forKey:)`](decodedecodable(__forkey_)~f53e82.md) — Decodes a decodable value associated with a given key.
- [`decodeTopLevelDecodable(_:forKey:)`](decodetopleveldecodable(__forkey_)~f53a7b.md) — Decodes a top-level decodable value associated with a given key.
- [`decodeBytes(forKey:returnedLength:)`](decodebytes(forkey_returnedlength_)~801f7f.md) — Decodes a stream of bytes associated with a given key.
- [`decodeDouble(forKey:)`](decodedouble(forkey_)~f24722.md) — Decodes a double-precision floating-point value associated with a given key.
- [`decodeFloat(forKey:)`](decodefloat(forkey_)~83b5ff.md) — Decodes a single-precision floating-point value associated with a given key.
- [`decodeInt32(forKey:)`](decodeint32(forkey_)~f9b093.md) — Decodes a 32-bit integer value associated with a given key.
- [`decodeInt64(forKey:)`](decodeint64(forkey_)~7fb5b8.md) — Decodes a 64-bit integer value associated with a given key.
- [`decodeObject(forKey:)`](decodeobject(forkey_)~c35619.md) — Decodes and returns an object associated with a given key.
- [`finishDecoding()`](finishdecoding().md) — Tells the receiver that you are finished decoding objects.
- [`decodingFailurePolicy`](decodingfailurepolicy.md) — The action to take when this unarchiver fails to decode an entry.
