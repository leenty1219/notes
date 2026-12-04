---
title: "CFXMLParserParse"
path: /documentation/corefoundation/cfxmlparserparse
url: https://developer.apple.com/documentation/corefoundation/cfxmlparserparse
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLParserParse

*Function*

Begins a parse of the XML data that was associated with the parser when it was created.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern Boolean CFXMLParserParse(CFXMLParserRef parser);
```

## Parameters

- `parser`: The XML parser to start.

## Return Value

`true` if the parse was successful, `false` otherwise.

## Discussion

Upon success, use the [`CFXMLParserGetDocument`](cfxmlparsergetdocument.md) function to get the product of the parse. Upon failure, use the [`CFXMLParserGetContext`](cfxmlparsergetcontext.md) or [`CFXMLParserCopyErrorDescription`](cfxmlparsercopyerrordescription.md) functions to get information about the error. It is an error to call the [`CFXMLParserParse`](cfxmlparserparse.md) function while a parse is already underway.

## See Also

### CFXMLParser Miscellaneous Functions

- [`CFXMLParserAbort`](cfxmlparserabort.md) — Causes a parser to abort with the given error code and description. *(deprecated)*
- [`CFXMLParserCopyErrorDescription`](cfxmlparsercopyerrordescription.md) — Returns the user-readable description of the current error condition. *(deprecated)*
- [`CFXMLParserCreate`](cfxmlparsercreate.md) — Creates a new XML parser for the specified XML data. *(deprecated)*
- [`CFXMLParserCreateWithDataFromURL`](cfxmlparsercreatewithdatafromurl.md) — Creates a new XML parser for the specified XML data at the specified URL. *(deprecated)*
- [`CFXMLParserGetCallBacks`](cfxmlparsergetcallbacks.md) — Returns the callbacks associated with an XML parser when it was created. *(deprecated)*
- [`CFXMLParserGetContext`](cfxmlparsergetcontext.md) — Returns the context for an XML parser. *(deprecated)*
- [`CFXMLParserGetDocument`](cfxmlparsergetdocument.md) — Returns the top-most object returned by the create XML structure callback. *(deprecated)*
- [`CFXMLParserGetLineNumber`](cfxmlparsergetlinenumber.md) — Returns the line number of the current parse location. *(deprecated)*
- [`CFXMLParserGetLocation`](cfxmlparsergetlocation.md) — Returns the character index of the current parse location. *(deprecated)*
- [`CFXMLParserGetSourceURL`](cfxmlparsergetsourceurl.md) — Returns the URL for the XML data being parsed. *(deprecated)*
- [`CFXMLParserGetStatusCode`](cfxmlparsergetstatuscode.md) — Returns a numeric code indicating the current status of the parser. *(deprecated)*
- [`CFXMLParserGetTypeID`](cfxmlparsergettypeid.md) — Returns the type identifier for the CFXMLParser opaque type. *(deprecated)*
