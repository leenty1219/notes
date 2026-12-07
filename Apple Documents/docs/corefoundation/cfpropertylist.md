---
title: "CFPropertyList"
path: /documentation/corefoundation/cfpropertylist
url: https://developer.apple.com/documentation/corefoundation/cfpropertylist
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPropertyList

*Type Alias*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFPropertyList = CFTypeRef
```

## Overview

CFPropertyList provides functions that convert property list objects to and from several serialized formats such as XML. The [`CFPropertyList`](cfpropertylist.md) type that denotes CFPropertyList objects is an abstract type for property list objects. Depending on the contents of the XML data used to create the property list, `CFPropertyListRef` can be any of the property list objects: CFData, CFString, CFArray, CFDictionary, CFDate, CFBoolean, and CFNumber. Note that if you use a property list to generate XML, the keys of any dictionaries in the property list must be CFString objects.

It is important to understand that CFPropertyList provides an abstraction for all the property list types—you can think of CFPropertyList in object-oriented terms as being the superclass of CFString, CFNumber, CFDictionary, and so on. When a Core Foundation function returns a `CFPropertyListRef`, it means that the value may be any of the property list types. For example, [`CFPreferencesCopyAppValue(_:_:)`](cfpreferencescopyappvalue(____)~20fd2c.md) returns a `CFPropertyListRef`. This means that the value returned can be a CFString object, a CFNumber object, a CFDictionary object, and so on again. You can use [`CFGetTypeID(_:)`](cfgettypeid(__)~c919b5.md) to determine what type of object a property list value is.

You use one of the `CFPropertyListCreate...` functions to create a property list object given an existing property list object, raw XML data (as in a file), or a stream. You can also convert a property list object to XML using the [`CFPropertyListCreateXMLData(_:_:)`](cfpropertylistcreatexmldata(____)~9eb8f3.md) function. You use the [`CFPropertyListWriteToStream(_:_:_:_:)`](cfpropertylistwritetostream(________)~985a08.md) function to write a property list to an output stream, and validate a property list object using the [`CFPropertyListIsValid(_:_:)`](cfpropertylistisvalid(____)~09dfa0.md) function. CFPropertyList properly takes care of endian issues—a property list (whether represented by a stream, XML, or a CFData object) created on a PowerPC-based Macintosh is correctly interpreted on an Intel-based Macintosh, and vice versa.

For code examples illustrating how to read and write property list files, see [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i) and in particular [Saving and Restoring Property Lists](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/Articles/Saving.html#//apple_ref/doc/uid/20001175).

## Topics

### Creating a Property List

- [`CFPropertyListCreateWithData(_:_:_:_:_:)`](cfpropertylistcreatewithdata(__________)~5850e0.md) — Creates a property list from a given CFData object.
- [`CFPropertyListCreateWithStream(_:_:_:_:_:_:)`](cfpropertylistcreatewithstream(____________)~c8d580.md) — Create and return a property list with a CFReadStream input.
- [`CFPropertyListCreateDeepCopy(_:_:_:)`](cfpropertylistcreatedeepcopy(______)~e864f5.md) — Recursively creates a copy of a given property list.
- [`CFPropertyListCreateFromXMLData(_:_:_:_:)`](cfpropertylistcreatefromxmldata(________)~5ca43e.md) — Creates a property list using the specified XML or binary property list data. *(deprecated)*
- [`CFPropertyListCreateFromStream(_:_:_:_:_:_:)`](cfpropertylistcreatefromstream(____________)~d8bf71.md) — Creates a property list using data from a stream. *(deprecated)*

### Exporting a Property List

- [`CFPropertyListCreateData(_:_:_:_:_:)`](cfpropertylistcreatedata(__________)~26bc7b.md) — Returns a CFData object containing a serialized representation of a given property list in a specified format.
- [`CFPropertyListWrite(_:_:_:_:_:)`](cfpropertylistwrite(__________)~de94f2.md) — Write the bytes of a serialized property list out to a stream.
- [`CFPropertyListCreateXMLData(_:_:)`](cfpropertylistcreatexmldata(____)~9eb8f3.md) — Creates an XML representation of the specified property list. *(deprecated)*
- [`CFPropertyListWriteToStream(_:_:_:_:)`](cfpropertylistwritetostream(________)~985a08.md) — Writes the bytes of a property list serialization out to a stream. *(deprecated)*

### Validating a Property List

- [`CFPropertyListIsValid(_:_:)`](cfpropertylistisvalid(____)~09dfa0.md) — Determines if a property list is valid.

### Data Types

- [`CFPropertyListMutabilityOptions`](cfpropertylistmutabilityoptions.md) — Type for flags that determine the degree of mutability of newly created property lists.

### Constants

- [`CFPropertyListFormat`](cfpropertylistformat.md) — Specifies the format of a property list.
- [Property List Mutability Options](property_list_mutability_options.md) — Option flags that determine the degree of mutability of newly created property lists.
- [Reading and Writing Error Codes](1429999-reading-and-writing-error-codes.md) — Error codes for property list reading and writing functions such as [`CFPropertyListCreateWithData(_:_:_:_:_:)`](cfpropertylistcreatewithdata(__________)~5850e0.md).

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
- [XML Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFXML/CFXML.html#//apple_ref/doc/uid/10000138i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
