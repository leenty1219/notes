---
title: "CFXMLNodeGetTypeCode"
path: /documentation/corefoundation/cfxmlnodegettypecode
url: https://developer.apple.com/documentation/corefoundation/cfxmlnodegettypecode
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLNodeGetTypeCode

*Function*

Returns the XML structure type code for a CFXMLNode object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFXMLNodeTypeCode CFXMLNodeGetTypeCode(CFXMLNodeRef node);
```

## Parameters

- `node`: The CFXMLNode object to examine.

## Return Value

The type code for `node`.

## See Also

### CFXMLNode Miscellaneous Functions

- [`CFXMLNodeCreate`](cfxmlnodecreate.md) — Creates a new CFXMLNode. *(deprecated)*
- [`CFXMLNodeCreateCopy`](cfxmlnodecreatecopy.md) — Creates a copy of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) — Returns the additional information pointer of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetString`](cfxmlnodegetstring.md) — Returns the data string from a CFXMLNode. *(deprecated)*
- [`CFXMLNodeGetTypeID`](cfxmlnodegettypeid.md) — Returns the type identifier code for the CFXMLNode opaque type. *(deprecated)*
- [`CFXMLNodeGetVersion`](cfxmlnodegetversion.md) — Returns the version number for a CFXMLNode object. *(deprecated)*
