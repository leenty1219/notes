---
title: "encodeValuesOfObjCTypes:"
path: /documentation/foundation/nscoder/encodevaluesofobjctypes:
url: https://developer.apple.com/documentation/foundation/nscoder/encodevaluesofobjctypes:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# encodeValuesOfObjCTypes:

*Instance Method*

Encodes a series of values of potentially differing Objective-C types.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) encodeValuesOfObjCTypes:(const char *) types;
```

## Discussion

`valueTypes` is a C string containing any number of type codes. The variable arguments to this method consist of one or more pointer arguments, each of which specifies a buffer containing the value to be encoded. For each type code in `valueTypes`, you must specify a corresponding pointer argument.

This method must be matched by a subsequent [`decodeValuesOfObjCTypes:`](decodevaluesofobjctypes_~54981d.md) message.

[`NSCoder`](../nscoder.md)’s implementation invokes [`encodeValue(ofObjCType:at:)`](encodevalue(ofobjctype_at_)~72a2e5.md) to encode individual types. Subclasses that implement the [`encodeValue(ofObjCType:at:)`](encodevalue(ofobjctype_at_)~72a2e5.md) method do not need to override this method. However, subclasses that provide a more efficient approach for encoding a series of values may override this method to implement that approach.

For information on creating Objective-C type codes suitable for `valueTypes`, see [Type Encodings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Articles/ocrtTypeEncodings.html#//apple_ref/doc/uid/TP40008048-CH100).

### Special Considerations

You should not use this method to encode Objective-C objects. See [`decodeArray(ofObjCType:count:at:)`](decodearray(ofobjctype_count_at_)~2a33d5.md) for more details.

## See Also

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
- [`encodeCInt(_:forKey:)`](encodecint(__forkey_)~283b55.md) — Encodes a C integer value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-2dprz~b7aa14.md) — Encodes an integer value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-5sk4z~183aae.md) — Encodes a 32-bit integer value and associates it with the string key.
- [`encode(_:forKey:)`](encode(__forkey_)-dixg~73d4ac.md) — Encodes a 64-bit integer value and associates it with the string key.
