---
title: "CFXMLTreeGetNode"
path: /documentation/corefoundation/cfxmltreegetnode
url: https://developer.apple.com/documentation/corefoundation/cfxmltreegetnode
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLTreeGetNode

*Function*

Returns the node of a CFXMLTree object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFXMLNodeRefCFXMLTreeGetNode(CFXMLTreeRef xmlTree);
```

## Parameters

- `xmlTree`: The CFXMLTree object whose node you wish to obtain.

## Return Value

The node of `xmlTree`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### CFXMLTree Miscellaneous Functions

- [`CFXMLCreateStringByEscapingEntities(_:_:_:)`](cfxmlcreatestringbyescapingentities(______)~797187.md) — Given a CFString object containing XML source with unescaped entities, returns a string with specified XML entities escaped.
- [`CFXMLCreateStringByUnescapingEntities(_:_:_:)`](cfxmlcreatestringbyunescapingentities(______)~400d49.md) — Given a CFString object containing XML source with escaped entities, returns a string with specified XML entities unescaped.
- [`CFXMLTreeCreateFromData`](cfxmltreecreatefromdata.md) — Parses the given XML data and returns the resulting CFXMLTree object. *(deprecated)*
- [`CFXMLTreeCreateFromDataWithError`](cfxmltreecreatefromdatawitherror.md) — Parses the given XML data and returns the resulting CFXMLTree object and any error information. *(deprecated)*
- [`CFXMLTreeCreateWithDataFromURL`](cfxmltreecreatewithdatafromurl.md) — Creates a new CFXMLTree object by loading the data to be parsed directly from a data source. *(deprecated)*
- [`CFXMLTreeCreateWithNode`](cfxmltreecreatewithnode.md) — Creates a childless, parentless CFXMLTree object node for a CFXMLNode object. *(deprecated)*
- [`CFXMLTreeCreateXMLData`](cfxmltreecreatexmldata.md) — Generates an XML document from a CFXMLTree object which is ready to be written to permanent storage. *(deprecated)*
