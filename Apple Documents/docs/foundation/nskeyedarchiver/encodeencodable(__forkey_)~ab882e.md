---
title: "encodeEncodable(_:forKey:)"
path: /documentation/foundation/nskeyedarchiver/encodeencodable(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/encodeencodable(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# encodeEncodable(_:forKey:)

*Instance Method*

Encodes a given value and associates it with a key.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@nonobjc func encodeEncodable<T>(_ value: T, forKey key: String) throws where T : Encodable
```

## Parameters

- `value`: The value to encode.
- `key`: The key with which to associate the encoded value.

## Discussion

If there’s a problem encoding the value you supply, this method throws an error based on the type of problem:

- The value fails to encode, or contains a nested value that fails to encode—this method throws the corresponding error.
- The value can’t be encoded as a property list—this method throws the [`EncodingError.invalidValue(_:_:)`](../../swift/encodingerror/invalidvalue(____)~dd43e8.md) error.

## See Also

### Encoding Data and Objects

- [`encode(_:forKey:)`](encode(__forkey_)-9pxhm~805d00.md) — Encodes a given Boolean value and associates it with a key.
- [`encodeBytes(_:length:forKey:)`](encodebytes(__length_forkey_)~95b472.md) — Encodes a given number of bytes from a given C array of bytes and associates them with a key.
- [`encodeConditionalObject(_:forKey:)`](encodeconditionalobject(__forkey_)~a0209d.md) — Encodes a reference to a given object and associates it with a key only if it has been unconditionally encoded elsewhere in the archive.
- [`encode(_:forKey:)`](encode(__forkey_)-1mkfl~937d3d.md) — Encodes a given `double` value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-67rcs~7e776b.md) — Encodes a given `float` value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-5i7tc~f9fa12.md) — Encodes a given 32-bit integer value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-ycdd~9aeaa0.md) — Encodes a given 64-bit integer value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-9f4n9~74ca1b.md) — Encodes a given object and associates it with a given key.
