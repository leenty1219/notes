---
title: "encodeCInt(_:forKey:)"
path: /documentation/foundation/nscoder/encodecint(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/encodecint(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# encodeCInt(_:forKey:)

*Instance Method*

Encodes a C integer value and associates it with the string key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func encodeCInt(_ value: Int32, forKey key: String)
```

## Discussion

Subclasses must override this method if they perform keyed coding.

## See Also

### Related Documentation

- [`decodeInt64(forKey:)`](decodeint64(forkey_)~7fb5b8.md) — Decodes and returns a 64-bit integer value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk...
- [`decodeCInt(forKey:)`](decodecint(forkey_)~046a64.md) — Decodes and returns an int value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk4z~183aae....
- [`decodeInt32(forKey:)`](decodeint32(forkey_)~f9b093.md) — Decodes and returns a 32-bit integer value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk...
- [`decodeInteger(forKey:)`](decodeinteger(forkey_)~392038.md) — Decodes and returns an NSInteger value that was previously encoded with [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](encode(__forkey_)-5sk4z~1...

### Encoding General Data

- [`encodeArray(ofObjCType:count:at:)`](encodearray(ofobjctype_count_at_)~041eed.md) — Encodes an array of the given Objective-C type, provided the number of items and a pointer.
- [`encode(_:forKey:)`](encode(__forkey_)-7o6mu~60833e.md) — Encodes a Boolean value and associates it with the string `key`.
- [`encodeBycopyObject(_:)`](encodebycopyobject(__)~c3bd13.md) — An encoding method for subclasses to override such that it creates a copy, rather than a proxy, when decoded.
- [`encodeByrefObject(_:)`](encodebyrefobject(__)~d61a6e.md) — An encoding method for subclasses to override such that it creates a proxy, rather than a copy, when decoded.
- [`encodeBytes(_:length:)`](encodebytes(__length_)~237824.md) — Encodes a buffer of data of an unspecified type.
- [`encodeBytes(_:length:forKey:)`](encodebytes(__length_forkey_)~95b472.md) — Encodes a buffer of data, given its length and a pointer, and associates it with a string key.
- [`encodeConditionalObject(_:)`](encodeconditionalobject(__)~195da2.md) — An encoding method for subclasses to override to conditionally encode an object, preserving common references to it.
- [`encodeConditionalObject(_:forKey:)`](encodeconditionalobject(__forkey_)~a0209d.md) — An encoding method for subclasses to override to conditionally encode an object, preserving common references to it, only if it has been unconditionally encoded.
- [`encode(_:)`](encode(__)-1qd1e~61dc97.md) — Encodes a given data object.
- [`encode(_:forKey:)`](encode(__forkey_)-9xiiu~911874.md) — Encodes a double-precision floating point value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-84cez~6fd7bd.md) — Encodes a floating point value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md) — Encodes an integer value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-5sk4z~183aae.md) — Encodes a 32-bit integer value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-dixg~73d4ac.md) — Encodes a 64-bit integer value and associates it with the string key.
- [`encode(_:)`](encode(__)-9648d~41c9d1.md) — Encodes an object.
