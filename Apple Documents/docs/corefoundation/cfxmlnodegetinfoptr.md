---
title: "CFXMLNodeGetInfoPtr"
path: /documentation/corefoundation/cfxmlnodegetinfoptr
url: https://developer.apple.com/documentation/corefoundation/cfxmlnodegetinfoptr
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLNodeGetInfoPtr

*Function*

Returns the additional information pointer of a CFXMLNode object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern const void *CFXMLNodeGetInfoPtr(CFXMLNodeRef node);
```

## Parameters

- `node`: The CFXMLNode object to examine.

## Return Value

A pointer to a structure containing additional information. The CFXMLNode version together with the node’s type determines the expected structure. See [`CFXMLNodeTypeCode`](cfxmlnodetypecode.md) for information about the possible structures returned. If the returned value is a Core Foundation object, ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### CFXMLNode Miscellaneous Functions

- [`CFXMLNodeCreate`](cfxmlnodecreate.md) — Creates a new CFXMLNode. *(deprecated)*
- [`CFXMLNodeCreateCopy`](cfxmlnodecreatecopy.md) — Creates a copy of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetString`](cfxmlnodegetstring.md) — Returns the data string from a CFXMLNode. *(deprecated)*
- [`CFXMLNodeGetTypeCode`](cfxmlnodegettypecode.md) — Returns the XML structure type code for a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetTypeID`](cfxmlnodegettypeid.md) — Returns the type identifier code for the CFXMLNode opaque type. *(deprecated)*
- [`CFXMLNodeGetVersion`](cfxmlnodegetversion.md) — Returns the version number for a CFXMLNode object. *(deprecated)*
