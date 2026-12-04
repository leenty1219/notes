---
title: "NSAppleEventDescriptor"
path: /documentation/foundation/nsappleeventdescriptor
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSAppleEventDescriptor

*Class*

A wrapper for the Apple event descriptor data type.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSAppleEventDescriptor
```

## Overview

An instance of [`NSAppleEventDescriptor`](nsappleeventdescriptor.md) represents a descriptor—the basic building block for Apple events. This class is a wrapper for the underlying Apple event descriptor data type, [`AEDesc`](../coreservices/aedesc.md). Scriptable Cocoa applications frequently work with instances of [`NSAppleEventDescriptor`](nsappleeventdescriptor.md), but should rarely need to work directly with the [`AEDesc`](../coreservices/aedesc.md) data structure.

A *descriptor* is a data structure that stores data and an accompanying four-character code. A descriptor can store a value, or it can store a list of other descriptors (which may also be lists). All the information in an Apple event is stored in descriptors and lists of descriptors, and every Apple event is itself a descriptor list that matches certain criteria.

> **Important**
>
>  An instance of `NSAppleEventDescriptor` can represent any kind of descriptor, from a simple value descriptor, to a descriptor list, to a full-fledged Apple event.

Descriptors can be used to build arbitrarily complex containers, so that one Apple event can represent a script statement such as `tell application "TextEdit" to get word 3 of paragraph 6 of document 3`.

In working with Apple event descriptors, it can be useful to understand some of the underlying data types. You’ll find terms such as descriptor, descriptor list, Apple event record, and Apple event defined in Building an Apple Event in Apple Events Programming Guide. You’ll also find information on the four-character codes used to identify information within a descriptor. Apple event data types are defined in [Apple Event Manager](../applicationservices/apple_event_manager.md). The values of many four-character codes used by Apple (and in some cases reused by developers) can be found in [AppleScript Terminology and Apple Event Codes](http://developer.apple.com/releasenotes/AppleScript/ASTerminology_AppleEventCodes/TermsAndCodes.html).

The most common reason to construct an Apple event with an instance of `NSAppleEventDescriptor` is to supply information in a return Apple event. The most common situation where you might need to extract information from an Apple event (as an instance of `NSAppleEventDescriptor`) is when an Apple event handler installed by your application is invoked, as described in “Installing an Apple Event Handler” in [How Cocoa Applications Handle Apple Events](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_handle_AEs/SAppsHandleAEs.html#//apple_ref/doc/uid/20001239). In addition, if you execute an AppleScript script using the `NSAppleScript` class, you get an instance of `NSAppleEventDescriptor` as the return value, from which you can extract any required information.

When you work with an instance of `NSAppleEventDescriptor`, you can access the underlying descriptor directly, if necessary, with the [`aeDesc`](nsappleeventdescriptor/aedesc.md) method. Other methods, including [`descriptorWithDescriptorType:bytes:length:`](nsappleeventdescriptor/descriptorwithdescriptortype_bytes_length_~498cc3.md) make it possible to create and initialize instances of `NSAppleEventDescriptor` without creating temporary instances of `NSData`.

The designated initializer for `NSAppleEventDescriptor` is [`init(aeDescNoCopy:)`](nsappleeventdescriptor/init(aedescnocopy_)-5cioa~2b6e48.md). However, it is unlikely that you will need to create a subclass of `NSAppleEventDescriptor`.

Cocoa doesn’t currently provide a mechanism for applications to directly send raw Apple events (though compiling and executing an AppleScript script with `NSAppleScript` may result in Apple events being sent). However, Cocoa applications have full access to the Apple Event Manager C APIs for working with Apple events. So, for example, you might use an instance of  `NSAppleEventDescriptor` to assemble an Apple event and call the Apple Event Manager function `AESend(_:_:_:_:_:_:_:)` to send it.

If you need to send Apple events, or if you need more information on some of the Apple event concepts described here, see Apple Events Programming Guide and [Apple Event Manager](../applicationservices/apple_event_manager.md).

## Topics

### Creating and Initializing Descriptors

- [`appleEvent(withEventClass:eventID:targetDescriptor:returnID:transactionID:)`](nsappleeventdescriptor/appleevent(witheventclass_eventid_targetdescriptor_returnid_transactionid_)~5e858f.md) — Creates a descriptor that represents an Apple event, initialized according to the specified information.
- [`init(boolean:)`](nsappleeventdescriptor/init(boolean_)~71f750.md) — Creates a descriptor initialized with type `typeBoolean` that stores the specified Boolean value.
- [`init(enumCode:)`](nsappleeventdescriptor/init(enumcode_)~9a1651.md) — Creates a descriptor initialized with type `typeEnumerated` that stores the specified enumerator data type value.
- [`init(int32:)`](nsappleeventdescriptor/init(int32_)~f42dd3.md) — Creates a descriptor initialized with Apple event type `typeSInt32` that stores the specified integer value.
- [`init(string:)`](nsappleeventdescriptor/init(string_)~61b880.md) — Creates a descriptor initialized with type `typeUnicodeText` that stores the text from the specified string.
- [`init(typeCode:)`](nsappleeventdescriptor/init(typecode_)~3d8f03.md) — Creates a descriptor initialized with type `typeType` that stores the specified type value.
- [`list()`](nsappleeventdescriptor/list().md) — Creates and initializes an empty list descriptor.
- [`null()`](nsappleeventdescriptor/null().md) — Creates and initializes a descriptor with no parameter or attribute values set.
- [`record()`](nsappleeventdescriptor/record().md) — Creates and initializes a descriptor for an Apple event record whose data has yet to be set.
- [`init(listDescriptor:)`](nsappleeventdescriptor/init(listdescriptor_)~9d41f3.md) — Initializes a newly allocated instance as an empty list descriptor.
- [`init(recordDescriptor:)`](nsappleeventdescriptor/init(recorddescriptor_)~0255ea.md) — Initializes a newly allocated instance as a descriptor that is an Apple event record.
- [`init(aeDescNoCopy:)`](nsappleeventdescriptor/init(aedescnocopy_)-5cioa~2b6e48.md) — Initializes a newly allocated instance as a descriptor for the specified Carbon `AEDesc` structure.
- [`init(descriptorType:bytes:length:)`](nsappleeventdescriptor/init(descriptortype_bytes_length_)~a8024d.md) — Initializes a newly allocated instance as a descriptor with the specified descriptor type and data (from an arbitrary sequence of bytes and a length count).
- [`init(descriptorType:data:)`](nsappleeventdescriptor/init(descriptortype_data_)~a8580e.md) — Initializes a newly allocated instance as a descriptor with the specified descriptor type and data (from an instance of `NSData`).
- [`init(eventClass:eventID:targetDescriptor:returnID:transactionID:)`](nsappleeventdescriptor/init(eventclass_eventid_targetdescriptor_returnid_transactionid_)~df9153.md) — Initializes a newly allocated instance as a descriptor for an Apple event, initialized with the specified values.

### Getting Information About a Descriptor

- [`aeDesc`](nsappleeventdescriptor/aedesc.md) — The `AEDesc` structure encapsulated by the receiver, if it has one.
- [`booleanValue`](nsappleeventdescriptor/booleanvalue.md) — The contents of the receiver as a Boolean value, coercing (to `typeBoolean`) if necessary.
- [`coerce(toDescriptorType:)`](nsappleeventdescriptor/coerce(todescriptortype_)~775561.md) — Returns a descriptor obtained by coercing the receiver to the specified type.
- [`data`](nsappleeventdescriptor/data.md) — The receiver’s data.
- [`descriptorType`](nsappleeventdescriptor/descriptortype.md) — The descriptor type of the receiver.
- [`enumCodeValue`](nsappleeventdescriptor/enumcodevalue.md) — The contents of the receiver as an enumeration type, coercing to `typeEnumerated` if necessary.
- [`int32Value`](nsappleeventdescriptor/int32value.md) — The contents of the receiver as an integer, coercing (to `typeSInt32`) if necessary.
- [`numberOfItems`](nsappleeventdescriptor/numberofitems.md) — The number of descriptors in the receiver’s descriptor list.
- [`stringValue`](nsappleeventdescriptor/stringvalue.md) — The contents of the receiver as a Unicode text string, coercing to `typeUnicodeText` if necessary.
- [`typeCodeValue`](nsappleeventdescriptor/typecodevalue.md) — The contents of the receiver as a type, coercing to `typeType` if necessary.

### Working With List Descriptors

- [`atIndex(_:)`](nsappleeventdescriptor/atindex(__)~739f63.md) — Returns the descriptor at the specified (one-based) position in the receiving descriptor list.
- [`insert(_:at:)`](nsappleeventdescriptor/insert(__at_)~2422c5.md) — Inserts a descriptor at the specified (one-based) position in the receiving descriptor list, replacing the existing descriptor, if any, at that position.
- [`remove(at:)`](nsappleeventdescriptor/remove(at_)~3e0c99.md) — Removes the descriptor at the specified (one-based) position in the receiving descriptor list.

### Working With Record Descriptors

- [`forKeyword(_:)`](nsappleeventdescriptor/forkeyword(__)~8e79d8.md) — Returns the receiver’s descriptor for the specified keyword.
- [`keywordForDescriptor(at:)`](nsappleeventdescriptor/keywordfordescriptor(at_)~c4d7b5.md) — Returns the keyword for the descriptor at the specified (one-based) position in the receiver.
- [`remove(withKeyword:)`](nsappleeventdescriptor/remove(withkeyword_)~871354.md) — Removes the receiver’s descriptor identified by the specified keyword.
- [`setDescriptor(_:forKeyword:)`](nsappleeventdescriptor/setdescriptor(__forkeyword_)~fa1a6b.md) — Adds a descriptor, identified by a keyword, to the receiver.

### Working With Apple Event Descriptors

- [`attributeDescriptor(forKeyword:)`](nsappleeventdescriptor/attributedescriptor(forkeyword_)~268aec.md) — Returns a descriptor for the receiver’s Apple event attribute identified by the specified keyword.
- [`eventClass`](nsappleeventdescriptor/eventclass.md) — The event class for the receiver.
- [`eventID`](nsappleeventdescriptor/eventid.md) — The event ID for the receiver.
- [`paramDescriptor(forKeyword:)`](nsappleeventdescriptor/paramdescriptor(forkeyword_)~6fcb79.md) — Returns a descriptor for the receiver’s Apple event parameter identified by the specified keyword.
- [`removeParamDescriptor(withKeyword:)`](nsappleeventdescriptor/removeparamdescriptor(withkeyword_)~d9283a.md) — Removes the receiver’s parameter descriptor identified by the specified keyword.
- [`returnID`](nsappleeventdescriptor/returnid.md) — The receiver’s return ID (the ID for a reply Apple event).
- [`setAttribute(_:forKeyword:)`](nsappleeventdescriptor/setattribute(__forkeyword_)~c69416.md) — Adds a descriptor to the receiver as an attribute identified by the specified keyword.
- [`setParam(_:forKeyword:)`](nsappleeventdescriptor/setparam(__forkeyword_)~8fd3ff.md) — Adds a descriptor to the receiver as an Apple event parameter identified by the specified keyword.
- [`transactionID`](nsappleeventdescriptor/transactionid.md) — The receiver’s transaction ID, if any.

### Supporting Types

- [`NSAppleEventDescriptor.SendOptions`](nsappleeventdescriptor/sendoptions.md)

### Initializers

- [`init(AEDescNoCopy:)`](nsappleeventdescriptor/init(aedescnocopy_)-236vs~0683f0.md)
- [`init(applicationURL:)`](nsappleeventdescriptor/init(applicationurl_)~823f21.md) — Creates and returns an application address descriptor using the specified application URL.
- [`init(bundleIdentifier:)`](nsappleeventdescriptor/init(bundleidentifier_)~005f3a.md) — Creates and returns an application address descriptor using the specified bundle identifier.
- [`init(coder:)`](nsappleeventdescriptor/init(coder_)~4dd5ba.md)
- [`init(date:)`](nsappleeventdescriptor/init(date_)~1daa1e.md) — Creates a descriptor that stores the specified date value.
- [`init(double:)`](nsappleeventdescriptor/init(double_)~0320ec.md) — Creates a descriptor initialized with Apple event type `typeIEEE64BitFloatingPoint` that stores the specified double value.
- [`init(fileURL:)`](nsappleeventdescriptor/init(fileurl_)~d18835.md) — Creates a descriptor that stores the specified file URL.
- [`init(processIdentifier:)`](nsappleeventdescriptor/init(processidentifier_)~a71fa6.md) — Creates and returns an application address descriptor using the specified process identifier.

### Instance Properties

- [`dateValue`](nsappleeventdescriptor/datevalue.md) — The contents of the receiver as a date, coercing if necessary.
- [`doubleValue`](nsappleeventdescriptor/doublevalue.md) — The contents of the receiver as a double value, coercing (to `typeIEEE64BitFloatingPoint`) if necessary.
- [`fileURLValue`](nsappleeventdescriptor/fileurlvalue.md) — The contents of the receiver as a file URL, coercing if necessary.
- [`isRecordDescriptor`](nsappleeventdescriptor/isrecorddescriptor.md) — Returns whether or not the receiver is a record-like descriptor.

### Instance Methods

- [`sendEvent(options:timeout:)`](nsappleeventdescriptor/sendevent(options_timeout_)~2b24cc.md) — Sends an Apple event.

### Type Methods

- [`currentProcess()`](nsappleeventdescriptor/currentprocess().md) — Creates and returns an application address descriptor using the current process.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Apple Event Handling

- [`NSAppleEventManager`](nsappleeventmanager.md) — A mechanism for registering handler routines for specific types of Apple events and dispatching events to those handlers.
