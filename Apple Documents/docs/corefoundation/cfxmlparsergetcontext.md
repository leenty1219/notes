---
title: "CFXMLParserGetContext"
path: /documentation/corefoundation/cfxmlparsergetcontext
url: https://developer.apple.com/documentation/corefoundation/cfxmlparsergetcontext
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLParserGetContext

*Function*

Returns the context for an XML parser.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern void CFXMLParserGetContext(CFXMLParserRef parser, CFXMLParserContext *context);
```

## Parameters

- `parser`: The XML parser to examine.
- `context`: On return, a pointer to the context structure for `parser`.

## Discussion

If you set a context for the parser, it will be passed to you as a parameter in each of the parser callback functions. The context data structure is application defined and associated with a parser using one of the `CFXMLParserCreate...` functions.

## See Also

### CFXMLParser Miscellaneous Functions

- [`CFXMLParserAbort`](cfxmlparserabort.md) — Causes a parser to abort with the given error code and description. *(deprecated)*
- [`CFXMLParserCopyErrorDescription`](cfxmlparsercopyerrordescription.md) — Returns the user-readable description of the current error condition. *(deprecated)*
- [`CFXMLParserCreate`](cfxmlparsercreate.md) — Creates a new XML parser for the specified XML data. *(deprecated)*
- [`CFXMLParserCreateWithDataFromURL`](cfxmlparsercreatewithdatafromurl.md) — Creates a new XML parser for the specified XML data at the specified URL. *(deprecated)*
- [`CFXMLParserGetCallBacks`](cfxmlparsergetcallbacks.md) — Returns the callbacks associated with an XML parser when it was created. *(deprecated)*
- [`CFXMLParserGetDocument`](cfxmlparsergetdocument.md) — Returns the top-most object returned by the create XML structure callback. *(deprecated)*
- [`CFXMLParserGetLineNumber`](cfxmlparsergetlinenumber.md) — Returns the line number of the current parse location. *(deprecated)*
- [`CFXMLParserGetLocation`](cfxmlparsergetlocation.md) — Returns the character index of the current parse location. *(deprecated)*
- [`CFXMLParserGetSourceURL`](cfxmlparsergetsourceurl.md) — Returns the URL for the XML data being parsed. *(deprecated)*
- [`CFXMLParserGetStatusCode`](cfxmlparsergetstatuscode.md) — Returns a numeric code indicating the current status of the parser. *(deprecated)*
- [`CFXMLParserGetTypeID`](cfxmlparsergettypeid.md) — Returns the type identifier for the CFXMLParser opaque type. *(deprecated)*
- [`CFXMLParserParse`](cfxmlparserparse.md) — Begins a parse of the XML data that was associated with the parser when it was created. *(deprecated)*
