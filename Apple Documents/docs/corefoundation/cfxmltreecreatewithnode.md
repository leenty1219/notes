---
title: "CFXMLTreeCreateWithNode"
path: /documentation/corefoundation/cfxmltreecreatewithnode
url: https://developer.apple.com/documentation/corefoundation/cfxmltreecreatewithnode
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLTreeCreateWithNode

*Function*

Creates a childless, parentless CFXMLTree object node for a CFXMLNode object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFXMLTreeRefCFXMLTreeCreateWithNode(CFAllocatorRef allocator, CFXMLNodeRef node);
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `node`: The CFXMLNode object to use when creating the new CFXMLTree object.

## Return Value

A CFXMLTree object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### CFXMLTree Miscellaneous Functions

- [`CFXMLCreateStringByEscapingEntities(_:_:_:)`](cfxmlcreatestringbyescapingentities(______)~797187.md) — Given a CFString object containing XML source with unescaped entities, returns a string with specified XML entities escaped.
- [`CFXMLCreateStringByUnescapingEntities(_:_:_:)`](cfxmlcreatestringbyunescapingentities(______)~400d49.md) — Given a CFString object containing XML source with escaped entities, returns a string with specified XML entities unescaped.
- [`CFXMLTreeCreateFromData`](cfxmltreecreatefromdata.md) — Parses the given XML data and returns the resulting CFXMLTree object. *(deprecated)*
- [`CFXMLTreeCreateFromDataWithError`](cfxmltreecreatefromdatawitherror.md) — Parses the given XML data and returns the resulting CFXMLTree object and any error information. *(deprecated)*
- [`CFXMLTreeCreateWithDataFromURL`](cfxmltreecreatewithdatafromurl.md) — Creates a new CFXMLTree object by loading the data to be parsed directly from a data source. *(deprecated)*
- [`CFXMLTreeCreateXMLData`](cfxmltreecreatexmldata.md) — Generates an XML document from a CFXMLTree object which is ready to be written to permanent storage. *(deprecated)*
- [`CFXMLTreeGetNode`](cfxmltreegetnode.md) — Returns the node of a CFXMLTree object. *(deprecated)*
