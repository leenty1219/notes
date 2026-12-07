---
title: "CFXMLNodeGetString"
path: /documentation/corefoundation/cfxmlnodegetstring
url: https://developer.apple.com/documentation/corefoundation/cfxmlnodegetstring
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLNodeGetString

*Function*

Returns the data string from a CFXMLNode.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFStringRefCFXMLNodeGetString(CFXMLNodeRef node);
```

## Parameters

- `node`: The CFXMLNode object to examine.

## Return Value

The data string from `node`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### CFXMLNode Miscellaneous Functions

- [`CFXMLNodeCreate`](cfxmlnodecreate.md) — Creates a new CFXMLNode. *(deprecated)*
- [`CFXMLNodeCreateCopy`](cfxmlnodecreatecopy.md) — Creates a copy of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) — Returns the additional information pointer of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetTypeCode`](cfxmlnodegettypecode.md) — Returns the XML structure type code for a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetTypeID`](cfxmlnodegettypeid.md) — Returns the type identifier code for the CFXMLNode opaque type. *(deprecated)*
- [`CFXMLNodeGetVersion`](cfxmlnodegetversion.md) — Returns the version number for a CFXMLNode object. *(deprecated)*
