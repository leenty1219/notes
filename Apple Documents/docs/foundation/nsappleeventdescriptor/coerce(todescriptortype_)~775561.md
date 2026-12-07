---
title: "coerce(toDescriptorType:)"
path: /documentation/foundation/nsappleeventdescriptor/coerce(todescriptortype:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/coerce(todescriptortype:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# coerce(toDescriptorType:)

*Instance Method*

Returns a descriptor obtained by coercing the receiver to the specified type.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func coerce(toDescriptorType descriptorType: DescType) -> NSAppleEventDescriptor?
```

## Parameters

- `descriptorType`: The descriptor type to coerce the receiver to.

## Return Value

A descriptor of the specified type, or `nil` if an error occurs.

## See Also

### Getting Information About a Descriptor

- [`aeDesc`](aedesc.md) — The `AEDesc` structure encapsulated by the receiver, if it has one.
- [`booleanValue`](booleanvalue.md) — The contents of the receiver as a Boolean value, coercing (to `typeBoolean`) if necessary.
- [`data`](data.md) — The receiver’s data.
- [`descriptorType`](descriptortype.md) — The descriptor type of the receiver.
- [`enumCodeValue`](enumcodevalue.md) — The contents of the receiver as an enumeration type, coercing to `typeEnumerated` if necessary.
- [`int32Value`](int32value.md) — The contents of the receiver as an integer, coercing (to `typeSInt32`) if necessary.
- [`numberOfItems`](numberofitems.md) — The number of descriptors in the receiver’s descriptor list.
- [`stringValue`](stringvalue.md) — The contents of the receiver as a Unicode text string, coercing to `typeUnicodeText` if necessary.
- [`typeCodeValue`](typecodevalue.md) — The contents of the receiver as a type, coercing to `typeType` if necessary.
