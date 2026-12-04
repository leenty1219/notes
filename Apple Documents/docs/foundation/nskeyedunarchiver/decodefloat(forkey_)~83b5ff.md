---
title: "decodeFloat(forKey:)"
path: /documentation/foundation/nskeyedunarchiver/decodefloat(forkey:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/decodefloat(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeFloat(forKey:)

*Instance Method*

Decodes a single-precision floating-point value associated with a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeFloat(forKey key: String) -> Float
```

## Parameters

- `key`: A key in the archive within the current decoding scope. `key` must not be `nil`.

## Return Value

The single-precision floating-point value associated with the key `key`. Returns `0.0` if `key` does not exist.

## Discussion

If the archived value was encoded as double precision, the type is coerced, loosing precision. If the archived value is too large for single precision, the method raises an `NSRangeException`.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](../nskeyedarchiver/encode(__forkey_)-67rcs~7e776b.md) — Encodes a given `float` value and associates it with a key.
- [`encode(_:forKey:)`](../nskeyedarchiver/encode(__forkey_)-1mkfl~937d3d.md) — Encodes a given `double` value and associates it with a key.

### Decoding Data

- [`containsValue(forKey:)`](containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether the archive contains a value for a given key within the current decoding scope.
- [`decodeDecodable(_:forKey:)`](decodedecodable(__forkey_)~f53e82.md) — Decodes a decodable value associated with a given key.
- [`decodeTopLevelDecodable(_:forKey:)`](decodetopleveldecodable(__forkey_)~f53a7b.md) — Decodes a top-level decodable value associated with a given key.
- [`decodeBool(forKey:)`](decodebool(forkey_)~ab49f6.md) — Decodes a Boolean value associated with a given key.
- [`decodeBytes(forKey:returnedLength:)`](decodebytes(forkey_returnedlength_)~801f7f.md) — Decodes a stream of bytes associated with a given key.
- [`decodeDouble(forKey:)`](decodedouble(forkey_)~f24722.md) — Decodes a double-precision floating-point value associated with a given key.
- [`decodeInt32(forKey:)`](decodeint32(forkey_)~f9b093.md) — Decodes a 32-bit integer value associated with a given key.
- [`decodeInt64(forKey:)`](decodeint64(forkey_)~7fb5b8.md) — Decodes a 64-bit integer value associated with a given key.
- [`decodeObject(forKey:)`](decodeobject(forkey_)~c35619.md) — Decodes and returns an object associated with a given key.
- [`finishDecoding()`](finishdecoding().md) — Tells the receiver that you are finished decoding objects.
- [`decodingFailurePolicy`](decodingfailurepolicy.md) — The action to take when this unarchiver fails to decode an entry.
