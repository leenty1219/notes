---
title: "decodeBytes(forKey:returnedLength:)"
path: /documentation/foundation/nskeyedunarchiver/decodebytes(forkey:returnedlength:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/decodebytes(forkey:returnedlength:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeBytes(forKey:returnedLength:)

*Instance Method*

Decodes a stream of bytes associated with a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeBytes(forKey key: String, returnedLength lengthp: UnsafeMutablePointer<Int>?) -> UnsafePointer<UInt8>?
```

## Parameters

- `key`: A key in the archive within the current decoding scope. `key` must not be `nil`.
- `lengthp`: Upon return, contains the number of bytes returned.

## Return Value

The stream of bytes associated with the key `key`. Returns `NULL` if `key` does not exist.

## Discussion

The returned value is a pointer to a temporary buffer owned by the receiver. The buffer goes away with the unarchiver, not the containing autorelease pool block. You must copy the bytes into your own buffer if you need the data to persist beyond the life of the receiver.

## See Also

### Related Documentation

- [`encodeBytes(_:length:forKey:)`](../nskeyedarchiver/encodebytes(__length_forkey_)~95b472.md) — Encodes a given number of bytes from a given C array of bytes and associates them with a key.

### Decoding Data

- [`containsValue(forKey:)`](containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether the archive contains a value for a given key within the current decoding scope.
- [`decodeDecodable(_:forKey:)`](decodedecodable(__forkey_)~f53e82.md) — Decodes a decodable value associated with a given key.
- [`decodeTopLevelDecodable(_:forKey:)`](decodetopleveldecodable(__forkey_)~f53a7b.md) — Decodes a top-level decodable value associated with a given key.
- [`decodeBool(forKey:)`](decodebool(forkey_)~ab49f6.md) — Decodes a Boolean value associated with a given key.
- [`decodeDouble(forKey:)`](decodedouble(forkey_)~f24722.md) — Decodes a double-precision floating-point value associated with a given key.
- [`decodeFloat(forKey:)`](decodefloat(forkey_)~83b5ff.md) — Decodes a single-precision floating-point value associated with a given key.
- [`decodeInt32(forKey:)`](decodeint32(forkey_)~f9b093.md) — Decodes a 32-bit integer value associated with a given key.
- [`decodeInt64(forKey:)`](decodeint64(forkey_)~7fb5b8.md) — Decodes a 64-bit integer value associated with a given key.
- [`decodeObject(forKey:)`](decodeobject(forkey_)~c35619.md) — Decodes and returns an object associated with a given key.
- [`finishDecoding()`](finishdecoding().md) — Tells the receiver that you are finished decoding objects.
- [`decodingFailurePolicy`](decodingfailurepolicy.md) — The action to take when this unarchiver fails to decode an entry.
