---
title: "CFXMLTree"
path: /documentation/corefoundation/cfxmltree
url: https://developer.apple.com/documentation/corefoundation/cfxmltree
kind: typealias
module: Core Foundation
platforms: "macOS"
---

# CFXMLTree

*Type Alias*

**Availability:** macOS

```swift
typealias CFXMLTree = CFTree
```

## Overview

A CFXMLTree object is simply a CFTree object whose context data is known to be a CFXMLNode object. CFXMLTree is derived from CFTree—you can pass CFXMLTree objects in all the CFTree functions. As such, a CFXMLTree object can be used to represent an entire XML document; the CFTree object provides the tree structure of the document, while the CFXMLNode objects identify and describe the nodes of the tree. An XML document can be parsed to a CFXMLTree object, and a CFXMLTree object can generate the data for the equivalent XML document. This opaque type is expected to be used in conjunction with CFXMLParser and CFXMLNode objects.

## Topics

### CFXMLTree Miscellaneous Functions

- [`CFXMLCreateStringByEscapingEntities(_:_:_:)`](cfxmlcreatestringbyescapingentities(______)~797187.md) — Given a CFString object containing XML source with unescaped entities, returns a string with specified XML entities escaped.
- [`CFXMLCreateStringByUnescapingEntities(_:_:_:)`](cfxmlcreatestringbyunescapingentities(______)~400d49.md) — Given a CFString object containing XML source with escaped entities, returns a string with specified XML entities unescaped.

### Constants

- [Error Dictionary Keys](error-dictionary-keys.md) — The keys used in an error dictionary returned by some functions to provide more information about XML parse errors.

## See Also

### Related Documentation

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
