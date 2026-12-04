---
title: "CFXMLNodeGetVersion"
path: /documentation/corefoundation/cfxmlnodegetversion
url: https://developer.apple.com/documentation/corefoundation/cfxmlnodegetversion
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLNodeGetVersion

*Function*

Returns the version number for a CFXMLNode object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFIndex CFXMLNodeGetVersion(CFXMLNodeRef node);
```

## Parameters

- `node`: The CFXMLNode object to examine.

## Return Value

The version number of `node`.

## See Also

### CFXMLNode Miscellaneous Functions

- [`CFXMLNodeCreate`](cfxmlnodecreate.md) — Creates a new CFXMLNode. *(deprecated)*
- [`CFXMLNodeCreateCopy`](cfxmlnodecreatecopy.md) — Creates a copy of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) — Returns the additional information pointer of a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetString`](cfxmlnodegetstring.md) — Returns the data string from a CFXMLNode. *(deprecated)*
- [`CFXMLNodeGetTypeCode`](cfxmlnodegettypecode.md) — Returns the XML structure type code for a CFXMLNode object. *(deprecated)*
- [`CFXMLNodeGetTypeID`](cfxmlnodegettypeid.md) — Returns the type identifier code for the CFXMLNode opaque type. *(deprecated)*
