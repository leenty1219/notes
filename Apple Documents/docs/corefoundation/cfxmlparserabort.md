---
title: "CFXMLParserAbort"
path: /documentation/corefoundation/cfxmlparserabort
url: https://developer.apple.com/documentation/corefoundation/cfxmlparserabort
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLParserAbort

*Function*

Causes a parser to abort with the given error code and description.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern void CFXMLParserAbort(CFXMLParserRef parser, CFXMLParserStatusCode errorCode, CFStringRef errorDescription);
```

## Parameters

- `parser`: The parser to abort.
- `errorCode`: The error code to return to the parser.
- `errorDescription`: The error description string to return to the parser. This value may not be `NULL`.

## Discussion

This function cannot be called asynchronously. In other words, it must be called from within a parser callback function.

## See Also

### CFXMLParser Miscellaneous Functions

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
- [`CFXMLParserParse`](cfxmlparserparse.md) — Begins a parse of the XML data that was associated with the parser when it was created. *(deprecated)*
