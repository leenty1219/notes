---
title: "CFXMLParserGetStatusCode"
path: /documentation/corefoundation/cfxmlparsergetstatuscode
url: https://developer.apple.com/documentation/corefoundation/cfxmlparsergetstatuscode
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLParserGetStatusCode

*Function*

Returns a numeric code indicating the current status of the parser.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFXMLParserStatusCode CFXMLParserGetStatusCode(CFXMLParserRef parser);
```

## Parameters

- `parser`: The XML parser to examine.

## Return Value

A status code indicating the current parser. See [`CFXMLParserStatusCode`](cfxmlparserstatuscode.md) for a list of possible status codes.

## Discussion

If an error has occurred, the code for the last error is returned. If no error has occurred, a status code is returned.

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
- [`CFXMLParserGetTypeID`](cfxmlparsergettypeid.md) — Returns the type identifier for the CFXMLParser opaque type. *(deprecated)*
- [`CFXMLParserParse`](cfxmlparserparse.md) — Begins a parse of the XML data that was associated with the parser when it was created. *(deprecated)*
