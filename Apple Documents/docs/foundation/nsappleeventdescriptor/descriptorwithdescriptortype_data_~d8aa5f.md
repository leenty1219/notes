---
title: "descriptorWithDescriptorType:data:"
path: /documentation/foundation/nsappleeventdescriptor/descriptorwithdescriptortype:data:
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/descriptorwithdescriptortype:data:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# descriptorWithDescriptorType:data:

*Type Method*

Creates a descriptor initialized with the specified event type that stores the specified data (from an instance of `NSData`).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
+ (NSAppleEventDescriptor *) descriptorWithDescriptorType:(DescType) descriptorType data:(NSData *) data;
```

## Parameters

- `descriptorType`: The descriptor type to be set in the returned descriptor.
- `data`: The data, as an instance of `NSData`, to be set in the returned descriptor.

## Return Value

A descriptor with the specified type and data, or `nil` if an error occurs.

## Discussion

You can use this method to create a descriptor that you can build into a complete Apple event by calling methods such as [`setAttribute(_:forKeyword:)`](setattribute(__forkeyword_)~c69416.md), [`setDescriptor(_:forKeyword:)`](setdescriptor(__forkeyword_)~fa1a6b.md), and [`setParam(_:forKeyword:)`](setparam(__forkeyword_)~8fd3ff.md).

## See Also

### Creating and Initializing Descriptors

- [`appleEvent(withEventClass:eventID:targetDescriptor:returnID:transactionID:)`](appleevent(witheventclass_eventid_targetdescriptor_returnid_transactionid_)~5e858f.md) — Creates a descriptor that represents an Apple event, initialized according to the specified information.
- [`init(boolean:)`](init(boolean_)~71f750.md) — Creates a descriptor initialized with type `typeBoolean` that stores the specified Boolean value.
- [`descriptorWithDescriptorType:bytes:length:`](descriptorwithdescriptortype_bytes_length_~498cc3.md) — Creates a descriptor initialized with the specified event type that stores the specified data (from a series of bytes).
- [`init(enumCode:)`](init(enumcode_)~9a1651.md) — Creates a descriptor initialized with type `typeEnumerated` that stores the specified enumerator data type value.
- [`init(int32:)`](init(int32_)~f42dd3.md) — Creates a descriptor initialized with Apple event type `typeSInt32` that stores the specified integer value.
- [`init(string:)`](init(string_)~61b880.md) — Creates a descriptor initialized with type `typeUnicodeText` that stores the text from the specified string.
- [`init(typeCode:)`](init(typecode_)~3d8f03.md) — Creates a descriptor initialized with type `typeType` that stores the specified type value.
- [`list()`](list().md) — Creates and initializes an empty list descriptor.
- [`null()`](null().md) — Creates and initializes a descriptor with no parameter or attribute values set.
- [`record()`](record().md) — Creates and initializes a descriptor for an Apple event record whose data has yet to be set.
- [`init(listDescriptor:)`](init(listdescriptor_)~9d41f3.md) — Initializes a newly allocated instance as an empty list descriptor.
- [`init(recordDescriptor:)`](init(recorddescriptor_)~0255ea.md) — Initializes a newly allocated instance as a descriptor that is an Apple event record.
- [`init(aeDescNoCopy:)`](init(aedescnocopy_)-5cioa~2b6e48.md) — Initializes a newly allocated instance as a descriptor for the specified Carbon `AEDesc` structure.
- [`init(descriptorType:bytes:length:)`](init(descriptortype_bytes_length_)~a8024d.md) — Initializes a newly allocated instance as a descriptor with the specified descriptor type and data (from an arbitrary sequence of bytes and a length count).
- [`init(descriptorType:data:)`](init(descriptortype_data_)~a8580e.md) — Initializes a newly allocated instance as a descriptor with the specified descriptor type and data (from an instance of `NSData`).
