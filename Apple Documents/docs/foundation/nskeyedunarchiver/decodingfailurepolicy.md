---
title: "decodingFailurePolicy"
path: /documentation/foundation/nskeyedunarchiver/decodingfailurepolicy
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/decodingfailurepolicy
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodingFailurePolicy

*Instance Property*

The action to take when this unarchiver fails to decode an entry.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var decodingFailurePolicy: NSCoder.DecodingFailurePolicy { get set }
```

## Discussion

The unarchiver may fail to decode an entry for the following reasons:

- The keyed archive data is corrupt or missing.
- A type mismatch occurs, such as expecting a class by calling [`decodeObject(of:forKey:)`](../nscoder/decodeobject(of_forkey_)-7tmft~2feff9.md), but the unarchiver encounters a numeric value for that key instead. This also occurs when [`decodeIntForKey:`](decodeintforkey_~5cd3c6.md) encounters a value encoded as floating-point, or vice versa.
- A secure coding violation occurs. This happens when attempting to decode an object that doesn’t conform to [`NSSecureCoding`](../nssecurecoding.md). This also happens when the encoded type doesn’t match any of the classes passed to [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-b9t5~ae85a2.md).

## See Also

### Decoding Data

- [`containsValue(forKey:)`](containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether the archive contains a value for a given key within the current decoding scope.
- [`decodeDecodable(_:forKey:)`](decodedecodable(__forkey_)~f53e82.md) — Decodes a decodable value associated with a given key.
- [`decodeTopLevelDecodable(_:forKey:)`](decodetopleveldecodable(__forkey_)~f53a7b.md) — Decodes a top-level decodable value associated with a given key.
- [`decodeBool(forKey:)`](decodebool(forkey_)~ab49f6.md) — Decodes a Boolean value associated with a given key.
- [`decodeBytes(forKey:returnedLength:)`](decodebytes(forkey_returnedlength_)~801f7f.md) — Decodes a stream of bytes associated with a given key.
- [`decodeDouble(forKey:)`](decodedouble(forkey_)~f24722.md) — Decodes a double-precision floating-point value associated with a given key.
- [`decodeFloat(forKey:)`](decodefloat(forkey_)~83b5ff.md) — Decodes a single-precision floating-point value associated with a given key.
- [`decodeInt32(forKey:)`](decodeint32(forkey_)~f9b093.md) — Decodes a 32-bit integer value associated with a given key.
- [`decodeInt64(forKey:)`](decodeint64(forkey_)~7fb5b8.md) — Decodes a 64-bit integer value associated with a given key.
- [`decodeObject(forKey:)`](decodeobject(forkey_)~c35619.md) — Decodes and returns an object associated with a given key.
- [`finishDecoding()`](finishdecoding().md) — Tells the receiver that you are finished decoding objects.
