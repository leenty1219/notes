---
title: "decodeInteger(forKey:)"
path: /documentation/foundation/nscoder/decodeinteger(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodeinteger(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeInteger(forKey:)

*Instance Method*

Decodes and returns an NSInteger value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk4z~183aae.md), or [`encode(_:forKey:)`](encode(__forkey_)-dixg~73d4ac.md) and associated with the string `key`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeInteger(forKey key: String) -> Int
```

## Discussion

If the encoded integer does not fit into the NSInteger size, the method raises an `NSRangeException`. Subclasses must override this method if they perform keyed coding.

## See Also

### Decoding General Data

- [`decodeArray(ofObjCType:count:at:)`](decodearray(ofobjctype_count_at_)~2a33d5.md) — Decodes an array of `count` items, whose Objective-C type is given by `itemType`.
- [`decodeBool(forKey:)`](decodebool(forkey_)~ab49f6.md) — Decodes and returns a boolean value that was previously encoded with [`encode(_:forKey:)`](encode(__forkey_)-7o6mu~60833e.md) and associated with the string `key`.
- [`decodeBytes(forKey:returnedLength:)`](decodebytes(forkey_returnedlength_)~801f7f.md) — Decodes a buffer of data that was previously encoded with [`encodeBytes(_:length:forKey:)`](encodebytes(__length_forkey_)~95b472.md) and associated with the string `key`.
- [`decodeBytes(withReturnedLength:)`](decodebytes(withreturnedlength_)~4f72d8.md) — Decodes a buffer of data whose types are unspecified.
- [`decodeData()`](decodedata().md) — Decodes and returns an `NSData` object that was previously encoded with [`encode(_:)`](encode(__)-1qd1e~61dc97.md). Subclasses must override this method.
- [`decodeDouble(forKey:)`](decodedouble(forkey_)~f24722.md) — Decodes and returns a double value that was previously encoded with either [`encode(_:forKey:)`](encode(__forkey_)-84cez~6fd7bd.md) or [`encode(_:forKey:)`](encode(__forkey_)-9xiiu~911874.md) and associated with the string `key`.
- [`decodeFloat(forKey:)`](decodefloat(forkey_)~83b5ff.md) — Decodes and returns a float value that was previously encoded with [`encode(_:forKey:)`](encode(__forkey_)-84cez~6fd7bd.md) or [`encode(_:forKey:)`](encode(__forkey_)-9xiiu~911874.md) and associated with the string `key`.
- [`decodeCInt(forKey:)`](decodecint(forkey_)~046a64.md) — Decodes and returns an int value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk4z~183aae....
- [`decodeInt32(forKey:)`](decodeint32(forkey_)~f9b093.md) — Decodes and returns a 32-bit integer value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk...
- [`decodeInt64(forKey:)`](decodeint64(forkey_)~7fb5b8.md) — Decodes and returns a 64-bit integer value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk...
- [`decodeObject()`](decodeobject().md) — Decodes and returns an object that was previously encoded with any of the `encode…Object` methods.
- [`decodeObject(forKey:)`](decodeobject(forkey_)~c35619.md) — Decodes and returns a previously-encoded object that was previously encoded with [`encode(_:forKey:)`](encode(__forkey_)-1mlmu~217d70.md) or [`encodeConditionalObject(_:forKey:)`](encodeconditionalobject(__forkey_)~a0209d.md) and associa...
- [`decodePoint()`](decodepoint().md) — Decodes and returns an NSPoint structure that was previously encoded with [`encode(_:)`](encode(__)-75jv4~07bb1f.md).
- [`decodePoint(forKey:)`](decodepoint(forkey_)~23a69c.md) — Decodes and returns an NSPoint structure that was previously encoded with [`encode(_:forKey:)`](encode(__forkey_)-27lif~2c8d5f.md).
- [`decodePropertyList()`](decodepropertylist().md) — Decodes a property list that was previously encoded with [`encodePropertyList(_:)`](encodepropertylist(__)~43941a.md).
