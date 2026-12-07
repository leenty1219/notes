---
title: "CFXMLParserCopyErrorDescription"
path: /documentation/corefoundation/cfxmlparsercopyerrordescription
url: https://developer.apple.com/documentation/corefoundation/cfxmlparsercopyerrordescription
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# CFXMLParserCopyErrorDescription

*Function*

Returns the user-readable description of the current error condition.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
extern CFStringRefCFXMLParserCopyErrorDescription(CFXMLParserRef parser);
```

## Parameters

- `parser`: The XML parser to examine.

## Return Value

A user-readable description of the current error condition, or `NULL` if no error occurred. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### CFXMLParser Miscellaneous Functions

- [`CFXMLParserAbort`](cfxmlparserabort.md) — Causes a parser to abort with the given error code and description. *(deprecated)*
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
