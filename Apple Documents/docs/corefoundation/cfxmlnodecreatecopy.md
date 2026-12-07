---
title: "CFXMLNodeCreateCopy"
path: /documentation/corefoundation/cfxmlnodecreatecopy
url: https://developer.apple.com/documentation/corefoundation/cfxmlnodecreatecopy
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLNodeCreateCopy

*Function*

Creates a copy of a CFXMLNode object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFXMLNodeRefCFXMLNodeCreateCopy(CFAllocatorRef alloc, CFXMLNodeRef origNode);
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `origNode`: The node to copy. Do not pass `NULL`.

## Return Value

A new CFXMLNode object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### CFXMLNode Miscellaneous Functions

- [`CFXMLNodeCreate`](cfxmlnodecreate.md) — Creates a new CFXMLNode. *(deprecated)*
- [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) — Returns the additional information pointer of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetString`](cfxmlnodegetstring.md) — Returns the data string from a CFXMLNode. *(deprecated)*
- [`CFXMLNodeGetTypeCode`](cfxmlnodegettypecode.md) — Returns the XML structure type code for a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetTypeID`](cfxmlnodegettypeid.md) — Returns the type identifier code for the CFXMLNode opaque type. *(deprecated)*
- [`CFXMLNodeGetVersion`](cfxmlnodegetversion.md) — Returns the version number for a CFXMLNode object. *(deprecated)*
