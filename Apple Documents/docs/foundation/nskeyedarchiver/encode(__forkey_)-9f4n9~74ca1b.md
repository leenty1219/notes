---
title: "encode(_:forKey:)"
path: /documentation/foundation/nskeyedarchiver/encode(_:forkey:)-9f4n9
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/encode(_:forkey:)-9f4n9
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# encode(_:forKey:)

*Instance Method*

Encodes a given object and associates it with a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func encode(_ object: Any?, forKey key: String)
```

## Parameters

- `object`: The value to encode. This value may be `nil`.
- `key`: The key with which to associate `objv`. This value must not be `nil`.

## See Also

### Related Documentation

- [`decodeObject(forKey:)`](../nskeyedunarchiver/decodeobject(forkey_)~c35619.md) — Decodes and returns an object associated with a given key.

### Encoding Data and Objects

- [`encodeEncodable(_:forKey:)`](encodeencodable(__forkey_)~ab882e.md) — Encodes a given value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-9pxhm~805d00.md) — Encodes a given Boolean value and associates it with a key.
- [`encodeBytes(_:length:forKey:)`](encodebytes(__length_forkey_)~95b472.md) — Encodes a given number of bytes from a given C array of bytes and associates them with a key.
- [`encodeConditionalObject(_:forKey:)`](encodeconditionalobject(__forkey_)~a0209d.md) — Encodes a reference to a given object and associates it with a key only if it has been unconditionally encoded elsewhere in the archive.
- [`encode(_:forKey:)`](encode(__forkey_)-1mkfl~937d3d.md) — Encodes a given `double` value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-67rcs~7e776b.md) — Encodes a given `float` value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-5i7tc~f9fa12.md) — Encodes a given 32-bit integer value and associates it with a key.
- [`encode(_:forKey:)`](encode(__forkey_)-ycdd~9aeaa0.md) — Encodes a given 64-bit integer value and associates it with a key.
