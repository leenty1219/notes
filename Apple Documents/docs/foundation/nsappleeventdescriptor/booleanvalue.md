---
title: "booleanValue"
path: /documentation/foundation/nsappleeventdescriptor/booleanvalue
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/booleanvalue
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# booleanValue

*Instance Property*

The contents of the receiver as a Boolean value, coercing (to `typeBoolean`) if necessary.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var booleanValue: Bool { get }
```

## Discussion

The contents of the descriptor, as a Boolean value, or `false` if an error occurs.

## See Also

### Getting Information About a Descriptor

- [`aeDesc`](aedesc.md) — The `AEDesc` structure encapsulated by the receiver, if it has one.
- [`coerce(toDescriptorType:)`](coerce(todescriptortype_)~775561.md) — Returns a descriptor obtained by coercing the receiver to the specified type.
- [`data`](data.md) — The receiver’s data.
- [`descriptorType`](descriptortype.md) — The descriptor type of the receiver.
- [`enumCodeValue`](enumcodevalue.md) — The contents of the receiver as an enumeration type, coercing to `typeEnumerated` if necessary.
- [`int32Value`](int32value.md) — The contents of the receiver as an integer, coercing (to `typeSInt32`) if necessary.
- [`numberOfItems`](numberofitems.md) — The number of descriptors in the receiver’s descriptor list.
- [`stringValue`](stringvalue.md) — The contents of the receiver as a Unicode text string, coercing to `typeUnicodeText` if necessary.
- [`typeCodeValue`](typecodevalue.md) — The contents of the receiver as a type, coercing to `typeType` if necessary.
