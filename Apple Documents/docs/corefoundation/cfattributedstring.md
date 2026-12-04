---
title: "CFAttributedString"
path: /documentation/corefoundation/cfattributedstring
url: https://developer.apple.com/documentation/corefoundation/cfattributedstring
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedString

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFAttributedString
```

## Overview

Instances of CFAttributedString manage character strings and associated sets of attributes (for example, font and kerning information) that apply to individual characters or ranges of characters in the string. CFAttributedString as defined in Core Foundation provides the basic container functionality, while higher levels provide definitions for standard attributes, their values, and additional behaviors involving these. CFAttributedString represents an immutable string—use [`CFMutableAttributedString`](cfmutableattributedstring.md) to create and manage an attributed string that can be changed after it has been created.

CFAttributedString is not a “subclass” of CFString; that is, it does not respond to CFString function calls. CFAttributedString conceptually contains a CFString to which it applies attributes. This protects you from ambiguities caused by the semantic differences between simple and attributed string.

Attributes are identified by key/value pairs stored in CFDictionary objects. Keys must be CFString objects, while the corresponding values are CFType objects of an appropriate type. See the attribute constants in NSAttributedString Application Kit Additions Reference or NSAttributedString UIKit Additions Reference for standard attribute names.

> **Important**
>
>  Attribute dictionaries set for an attributed string must always be created with [`kCFCopyStringDictionaryKeyCallBacks`](kcfcopystringdictionarykeycallbacks.md) for their dictionary key callbacks and [`kCFTypeDictionaryValueCallBacks`](kcftypedictionaryvaluecallbacks.md) for their value callbacks; otherwise it’s an error.

CFAttributedString is “toll-free bridged” with its Foundation counterpart, [`NSAttributedString`](../foundation/nsattributedstring.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSAttributedString *` parameter, you can pass in a `CFAttributedStringRef`, and in a function where you see a `CFAttributedStringRef` parameter, you can pass in an [`NSAttributedString`](../foundation/nsattributedstring.md) instance. This also applies to concrete subclasses of [`NSAttributedString`](../foundation/nsattributedstring.md). See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a CFAttributedString

- [`CFAttributedStringCreate(_:_:_:)`](cfattributedstringcreate(______)~571cd3.md) — Creates an attributed string with specified string and attributes.
- [`CFAttributedStringCreateCopy(_:_:)`](cfattributedstringcreatecopy(____)~ff16d4.md) — Creates an immutable copy of an attributed string.
- [`CFAttributedStringCreateWithSubstring(_:_:_:)`](cfattributedstringcreatewithsubstring(______)~0cd39a.md) — Creates a sub-attributed string from the specified range.
- [`CFAttributedStringGetLength(_:)`](cfattributedstringgetlength(__)~8eba00.md) — Returns the length of the attributed string in characters.
- [`CFAttributedStringGetString(_:)`](cfattributedstringgetstring(__)~0b990d.md) — Returns the string for an attributed string.

### Accessing Attributes

- [`CFAttributedStringGetAttribute(_:_:_:_:)`](cfattributedstringgetattribute(________)~0cbb4f.md) — Returns the value of a given attribute of an attributed string at a specified location.
- [`CFAttributedStringGetAttributes(_:_:_:)`](cfattributedstringgetattributes(______)~80e498.md) — Returns the attributes of an attributed string at a specified location.
- [`CFAttributedStringGetAttributeAndLongestEffectiveRange(_:_:_:_:_:)`](cfattributedstringgetattributeandlongesteffectiverange(__________)~715411.md) — Returns the value of a given attribute of an attributed string at a specified location.
- [`CFAttributedStringGetAttributesAndLongestEffectiveRange(_:_:_:_:)`](cfattributedstringgetattributesandlongesteffectiverange(________)~064add.md) — Returns the attributes of an attributed string at a specified location.

### Getting Attributed String Properties

- [`CFAttributedStringGetTypeID()`](cfattributedstringgettypeid().md) — Returns the type identifier for the CFAttributedString opaque type.

## Relationships

### Inherited By

- [`CFMutableAttributedString`](cfmutableattributedstring.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
- [String Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/introCFStrings.html#//apple_ref/doc/uid/10000131i)
- [Data Formatting Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDataFormatting/Articles/CFDataFormatting.html#//apple_ref/doc/uid/10000176i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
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
- [`CFFileDescriptor`](cffiledescriptor.md)
