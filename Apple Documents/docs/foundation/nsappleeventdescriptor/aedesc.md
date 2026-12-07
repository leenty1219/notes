---
title: "aeDesc"
path: /documentation/foundation/nsappleeventdescriptor/aedesc
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/aedesc
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# aeDesc

*Instance Property*

The `AEDesc` structure encapsulated by the receiver, if it has one.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var aeDesc: UnsafePointer<AEDesc>? { get }
```

## Discussion

If the receiver has a valid `AEDesc` structure, returns a pointer to it; otherwise returns `nil`.

## See Also

### Getting Information About a Descriptor

- [`booleanValue`](booleanvalue.md) — The contents of the receiver as a Boolean value, coercing (to `typeBoolean`) if necessary.
- [`coerce(toDescriptorType:)`](coerce(todescriptortype_)~775561.md) — Returns a descriptor obtained by coercing the receiver to the specified type.
- [`data`](data.md) — The receiver’s data.
- [`descriptorType`](descriptortype.md) — The descriptor type of the receiver.
- [`enumCodeValue`](enumcodevalue.md) — The contents of the receiver as an enumeration type, coercing to `typeEnumerated` if necessary.
- [`int32Value`](int32value.md) — The contents of the receiver as an integer, coercing (to `typeSInt32`) if necessary.
- [`numberOfItems`](numberofitems.md) — The number of descriptors in the receiver’s descriptor list.
- [`stringValue`](stringvalue.md) — The contents of the receiver as a Unicode text string, coercing to `typeUnicodeText` if necessary.
- [`typeCodeValue`](typecodevalue.md) — The contents of the receiver as a type, coercing to `typeType` if necessary.
