---
title: "appleEvent(withEventClass:eventID:targetDescriptor:returnID:transactionID:)"
path: /documentation/foundation/nsappleeventdescriptor/appleevent(witheventclass:eventid:targetdescriptor:returnid:transactionid:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/appleevent(witheventclass:eventid:targetdescriptor:returnid:transactionid:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEvent(withEventClass:eventID:targetDescriptor:returnID:transactionID:)

*Type Method*

Creates a descriptor that represents an Apple event, initialized according to the specified information.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func appleEvent(withEventClass eventClass: AEEventClass, eventID: AEEventID, targetDescriptor: NSAppleEventDescriptor?, returnID: AEReturnID, transactionID: AETransactionID) -> NSAppleEventDescriptor
```

## Parameters

- `eventClass`: The event class to be set in the returned descriptor.
- `eventID`: The event ID to be set in the returned descriptor.
- `targetDescriptor`: A pointer to a descriptor that identifies the target application for the Apple event. Passing `nil` results in an Apple event descriptor that has no `keyAddressAttr` attribute (it is valid for an Apple event to have no target address attribute).
- `returnID`: The return ID to be set in the returned descriptor. If you pass a value of `kAutoGenerateReturnID`, the Apple Event Manager assigns the created Apple event a return ID that is unique to the current session. If you pass any other value, the Apple Event Manager assigns that value for the ID.
- `transactionID`: The transaction ID to be set in the returned descriptor. A transaction is a sequence of Apple events that are sent back and forth between client and server applications, beginning with the client’s initial request for a service. All Apple events that are part of a transaction must have the same transaction ID. You can specify `kAnyTransactionID` if the Apple event is not one of a series of interdependent Apple events.

## Return Value

A descriptor for an Apple event, initialized according to the specified parameter values, or `nil` if an error occurs.

## Discussion

Constants such as `kAutoGenerateReturnID` and `kAnyTransactionID` are defined in `AE.framework`, a subframework of `ApplicationServices.framework`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Creating and Initializing Descriptors

- [`init(boolean:)`](init(boolean_)~71f750.md) — Creates a descriptor initialized with type `typeBoolean` that stores the specified Boolean value.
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
- [`init(eventClass:eventID:targetDescriptor:returnID:transactionID:)`](init(eventclass_eventid_targetdescriptor_returnid_transactionid_)~df9153.md) — Initializes a newly allocated instance as a descriptor for an Apple event, initialized with the specified values.
